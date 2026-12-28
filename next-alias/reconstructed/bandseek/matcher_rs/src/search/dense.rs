use std::ops::{ControlFlow, Range};

use super::{Hit, simd};

pub(crate) type State = u32;

// Only a full table can expose its states to streaming and batch scans.
// A general table may verify a common tail against the input slice.
pub(crate) type Dfa = Table<false>;
pub(crate) type General = Table<true>;

const BLOCK: usize = 8;
// Permit large flat tables where an extra load per byte hurts the hot loop.
// Beyond this budget share 8-entry blocks instead of copying whole rows.
const FLAT_BYTES: usize = 128 << 20;

// The flat table stores destinations directly. Wider automata can share
// blocks inherited from failure rows, copying only blocks with trie edges.
// Put the byte map at offset zero for direct indexed loads.
#[repr(C)]
pub(crate) struct Table<const GENERAL: bool> {
    classes: [u8; 256],
    rows: Vec<u32>,
    pub(super) first_match: u32,
    shift: u32,
    blocks: Vec<[u32; BLOCK]>,
    heads: Box<[Head]>,
    patterns: Vec<Pattern>,
    min_prefix: usize,
    max_prefix: usize,
    deeper: Box<[Range<State>]>,
    needles: Vec<u8>,
    rewind: usize,
    tail: Box<[u8]>,
    folded: bool,
    band: Option<(simd::Backend, u8, u8)>,
}

struct Head {
    id: u32,
    // Nonzero only if the trie prefix itself matches, rather than a
    // proper suffix inherited from its failure state.
    terminal_len: u32,
}

struct Pattern {
    len: u32,
    suffix: u32,
}

const NONE: u32 = u32::MAX;

// Removing the same number of trailing bytes from every pattern keeps
// both end order and suffix ties. Limit verification to one cache line
// and retain a nonempty UTF-8 prefix, even for a repeated single scalar.
pub(super) fn common_tail<'a>(words: &[&'a str]) -> &'a [u8] {
    let first = words[0];
    let mut n = first.len().saturating_sub(1).min(64);
    for word in &words[1..] {
        n = word
            .bytes()
            .rev()
            .zip(first.bytes().rev())
            .take(n.min(word.len().saturating_sub(1)))
            .take_while(|(x, y)| x == y)
            .count();
        if n == 0 {
            return &[];
        }
    }
    &first.as_bytes()[first.ceil_char_boundary(first.len() - n)..]
}

// A hit must contain a selected byte within the first rewind + 1
// bytes. Select from the shortest word first to avoid committing to a
// rare byte that only occurs in a long extension.
fn rare_bytes(words: &[&str], folded: bool) -> Option<(Vec<u8>, usize)> {
    use memchr::arch::all::packedpair::Pair;
    let mut keys = Vec::with_capacity(3);
    let mut rewind = 0;
    let shortest = words.iter().min_by_key(|word| word.len())?;
    for word in std::iter::once(shortest).chain(words) {
        let b = word.as_bytes();
        let at = if let Some(at) = b.iter().position(|v| keys.contains(v)) {
            at
        } else {
            let at = Pair::new(b).map_or(0, |pair| usize::from(pair.index1()));
            let byte = b[at];
            keys.push(byte);
            if folded && byte.is_ascii_lowercase() {
                keys.push(byte.to_ascii_uppercase());
            }
            if keys.len() > 3 {
                return None;
            }
            at
        };
        rewind = rewind.max(at);
    }
    Some((keys, rewind))
}

impl<const GENERAL: bool> Table<GENERAL> {
    pub(super) fn build(words: &[&str], folded: bool) -> Option<Self> {
        Self::with_budget(words, folded, FLAT_BYTES)
    }

    pub(super) fn with_budget(words: &[&str], folded: bool, budget: usize) -> Option<Self> {
        if words.is_empty() || words.len() >= NONE as usize {
            return None;
        }
        let original = words;
        let tail = if GENERAL { common_tail(words) } else { &[] };
        let prefixes;
        let words = if !tail.is_empty() {
            prefixes = words
                .iter()
                .map(|s| &s[..s.len() - tail.len()])
                .collect::<Vec<_>>();
            &prefixes[..]
        } else {
            words
        };
        // Read sorted literals directly at each depth. Trimming a shared
        // tail can change prefix order, so remap output IDs when needed.
        let mut order = Vec::new();
        let sorted;
        let words = if words.is_sorted() {
            words
        } else {
            order.extend(0..words.len());
            order.sort_unstable_by_key(|&i| (words[i], i));
            sorted = order.iter().map(|&i| words[i]).collect::<Vec<_>>();
            &sorted
        };
        let mut classes = [0; 256];
        let (mut low, mut high) = (u8::MAX, 0);
        let mut width = 1usize;
        let mut count = 1usize;
        let (mut min_prefix, mut max_prefix) = (usize::MAX, 0);
        let mut prev: &[u8] = &[];
        let mut starts = Vec::new();
        for literal in words {
            let word = literal.as_bytes();
            if word.is_empty() || (folded && word.iter().any(u8::is_ascii_uppercase)) {
                return None;
            }
            min_prefix = min_prefix.min(word.len());
            max_prefix = max_prefix.max(word.len());
            let common = prev.iter().zip(word).take_while(|(a, b)| a == b).count();
            count = count.checked_add(word.len() - common)?;
            if common == 0 && starts.len() <= 3 {
                starts.push(word[0]);
                if folded && word[0].is_ascii_lowercase() {
                    starts.push(word[0].to_ascii_uppercase());
                }
            }
            for &b in &word[common..] {
                if classes[b as usize] == 0 {
                    low = low.min(if folded { b.to_ascii_uppercase() } else { b });
                    high = high.max(b);
                    classes[b as usize] = u8::try_from(width).ok()?;
                    if folded {
                        classes[b.to_ascii_uppercase() as usize] = width as u8;
                    }
                    width += 1;
                }
            }
            prev = word;
        }
        if starts.len() > 3 {
            starts.clear();
        }
        let mut rewind = 0;
        if (GENERAL || (original.len() <= super::plan::SMALL_DICTIONARY && starts.is_empty()))
            && let Some((keys, offset)) = rare_bytes(original, folded)
            && (starts.is_empty() || keys.len() <= starts.len())
        {
            starts = keys;
            rewind = offset;
        }
        // Sorted endpoints prove a shared scalar. Its final byte can
        // distinguish literals with the same UTF-8 leading byte.
        if let [lead] = starts.as_mut_slice()
            && !lead.is_ascii()
            && let Some(ch) = words[0].chars().next()
            && words[words.len() - 1].starts_with(ch)
        {
            rewind = ch.len_utf8() - 1;
            *lead = words[0].as_bytes()[rewind];
        }
        let stride = width.next_power_of_two();
        let block = if count <= budget / size_of::<u32>() / stride {
            1
        } else if GENERAL {
            BLOCK
        } else {
            return None;
        };
        let width = stride.div_ceil(block);
        let shift = width.trailing_zeros();
        let size = count.checked_mul(width)?;
        u32::try_from(size).ok()?;
        // Each non-root row will be fully overwritten by its failure row.
        let mut storage = Vec::new();
        storage.try_reserve_exact(size).ok()?;
        let rows = &mut storage.spare_capacity_mut()[..size];
        rows[..width].fill(std::mem::MaybeUninit::new(0u32));
        let mut blocks = Vec::new();
        if block > 1 {
            blocks.try_reserve_exact(count).ok()?;
            blocks.push([0u32; BLOCK]);
        }
        // Matching rows grow backwards, including inherited matches.
        // Long chains can inherit an output on every row even when
        // the dictionary has only two words.
        let mut heads: Vec<Head> = Vec::with_capacity(words.len().max(max_prefix).min(count - 1));
        let mut deeper = Vec::with_capacity((max_prefix - min_prefix).div_ceil(2));
        let mut patterns: Vec<_> = original
            .iter()
            .map(|s| Pattern {
                len: (s.len() - tail.len()) as u32,
                suffix: NONE,
            })
            .collect();
        // Every sorted prefix interval represents one state. At depth d the
        // failure row is shorter and complete. Its edge names the child's
        // failure state, whose outputs are already known at depth <= d.
        let mut level = vec![(0, words.len(), 0usize, 0usize)];
        let mut next = Vec::new();
        let mut depth = 0;
        let (mut lo, mut hi) = (width, size);
        while !level.is_empty() {
            for &(mut i, end, row, fail) in &level {
                if row != 0 {
                    rows.copy_within(fail..fail + width, row);
                }
                while i < end {
                    let a = i;
                    let b = words[i].as_bytes()[depth];
                    i += 1;
                    while i < end && words[i].as_bytes()[depth] == b {
                        i += 1;
                    }
                    let class = classes[b as usize] as usize;
                    let col = class / block;
                    let edge = row + col;
                    let inherited = if block == 1 || row == 0 {
                        0
                    } else {
                        // SAFETY: failure rows are strictly shallower and complete.
                        unsafe { rows[fail + col].assume_init() }
                    };
                    // SAFETY: the root was initialized above. Each other row
                    // was copied in full from its completed failure row.
                    let slot = unsafe { rows[edge].assume_init_mut() };
                    let target = if block == 1 {
                        slot
                    } else {
                        if *slot == inherited {
                            // Each private block needs a distinct trie edge.
                            // Including the zero block, there are at most count.
                            let private = blocks.len() as u32;
                            blocks.push(blocks[*slot as usize]);
                            *slot = private;
                        }
                        &mut blocks[*slot as usize][class % BLOCK]
                    };
                    let fallback = *target as usize;
                    // Number rows from the end. Nonmatching failures
                    // fall outside the heads built so far.
                    let mut output = heads
                        .get((size - 1 - fallback) >> shift)
                        .map_or(NONE, |head| head.id);
                    let mut start = a;
                    while start < i && words[start].len() == depth + 1 {
                        start += 1;
                    }
                    for index in (a..start).rev() {
                        let id = if order.is_empty() {
                            index
                        } else {
                            order[index]
                        };
                        patterns[id].suffix = output;
                        output = id as u32;
                    }
                    // Allocate matching rows from the high end, so a single
                    // comparison tests a pre-multiplied transition offset.
                    let child = if output == NONE {
                        lo += width;
                        lo - width
                    } else {
                        hi -= width;
                        heads.push(Head {
                            id: output,
                            terminal_len: if a < start { (depth + 1) as u32 } else { 0 },
                        });
                        hi
                    };
                    *target = child as u32;
                    next.push((start, i, child, fallback));
                }
            }
            level.clear();
            std::mem::swap(&mut level, &mut next);
            depth += 1;
            // All rows through this depth have been allocated from the
            // two ends. Exactly the deeper prefixes occupy the gap. A
            // first hit needs this test only between the two length bounds.
            if depth >= min_prefix && depth < max_prefix && (depth - min_prefix).is_multiple_of(2) {
                deeper.push(lo as State..hi as State);
            }
        }
        // Every allocated child is queued exactly once, including leaves.
        // Meeting cursors and an empty queue prove all rows were filled.
        assert_eq!(lo, hi);
        // SAFETY: each of the size reserved slots now holds a u32.
        unsafe { storage.set_len(size) };
        Some(Self {
            classes,
            blocks,
            rows: storage,
            shift,
            first_match: hi as u32,
            heads: heads.into_boxed_slice(),
            patterns,
            tail: tail.into(),
            folded,
            min_prefix,
            max_prefix,
            deeper: deeper.into_boxed_slice(),
            band: if !GENERAL && starts.is_empty() && min_prefix >= 3 {
                simd::Backend::detect().map(|backend| (backend, low, high))
            } else {
                None
            },
            needles: starts,
            rewind,
        })
    }

    #[inline]
    pub(crate) fn next_state(&self, state: State, b: u8) -> State {
        let class = self.classes[b as usize] as usize;
        if !GENERAL || self.blocks.is_empty() {
            self.rows[state as usize + class]
        } else {
            let edge = self.rows[state as usize + class / BLOCK];
            self.blocks[edge as usize][class % BLOCK]
        }
    }

    #[inline]
    pub(crate) fn is_match(&self, state: State) -> bool {
        state >= self.first_match
    }

    pub(crate) fn pattern_len(&self, id: usize) -> usize {
        self.patterns[id].len as usize
    }

    pub(crate) fn max_pattern_len(&self) -> usize {
        self.max_prefix + self.tail.len()
    }

    pub(super) fn min_pattern_len(&self) -> usize {
        self.min_prefix + self.tail.len()
    }

    pub(super) fn patterns_len(&self) -> usize {
        self.patterns.len()
    }

    pub(super) fn filtered(&self) -> bool {
        !self.needles.is_empty()
    }

    pub(super) fn candidate(&self, bytes: &[u8]) -> Option<usize> {
        match *self.needles.as_slice() {
            [a] => memchr::memchr(a, bytes),
            [a, b] => memchr::memchr2(a, b, bytes),
            [a, b, c] => memchr::memchr3(a, b, c, bytes),
            _ => Some(0),
        }
    }

    #[inline]
    pub(crate) fn outputs(&self, state: State) -> impl Iterator<Item = usize> + '_ {
        let mut id = self.heads[self.state_index(state)].id;
        std::iter::from_fn(move || {
            if id == NONE {
                return None;
            }
            let current = id as usize;
            id = self.patterns[id as usize].suffix;
            Some(current)
        })
    }

    pub(super) fn state_index(&self, state: State) -> usize {
        (self.rows.len() - 1 - state as usize) >> self.shift
    }

    pub(super) fn longest(&self, state: State) -> usize {
        debug_assert!(self.is_match(state));
        self.heads[self.state_index(state)].id as usize
    }

    #[inline]
    fn accepts(&self, bytes: &[u8], end: usize) -> bool {
        !GENERAL
            || self.tail.is_empty()
            || bytes[end..].get(..self.tail.len()).is_some_and(|s| {
                if self.folded {
                    s.eq_ignore_ascii_case(&self.tail)
                } else {
                    s == self.tail.as_ref()
                }
            })
    }
    #[inline]
    fn scan<B>(
        &self,
        bytes: &[u8],
        start: usize,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut state = 0;
        // A sub-vector search cannot amortize repeated candidate probes.
        if !self.filtered() || bytes.len() - start < 16 {
            for (offset, &b) in bytes[start..].iter().enumerate() {
                state = self.next_state(state, b);
                if self.is_match(state) && self.accepts(bytes, start + offset + 1) {
                    visit(state, start + offset + 1)?;
                }
            }
        } else if GENERAL || self.rewind != 0 {
            return self.scan_candidates::<true, B>(bytes, start, visit);
        } else {
            return self.scan_candidates::<false, B>(bytes, start, visit);
        }
        ControlFlow::Continue(())
    }

    // First-byte filters never rewind. Keep resume checks out of their hot loop.
    #[inline(always)]
    fn scan_candidates<const REWIND: bool, B>(
        &self,
        bytes: &[u8],
        start: usize,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut state = 0;
        let mut pos = start;
        let mut resume = start;
        while pos < bytes.len() {
            if state == 0 && (!REWIND || pos >= resume) {
                let Some(skip) = self.candidate(&bytes[pos..]) else {
                    break;
                };
                // Search each byte at most once, even when the chosen
                // byte is deep inside a pattern and we must rewind.
                resume = pos + skip + 1;
                pos += if REWIND {
                    skip.saturating_sub(self.rewind)
                } else {
                    skip
                };
            }
            state = self.next_state(state, bytes[pos]);
            pos += 1;
            if self.is_match(state) && self.accepts(bytes, pos) {
                visit(state, pos)?;
            }
        }
        ControlFlow::Continue(())
    }

    #[inline]
    pub(super) fn refine(&self, bytes: &[u8], mut state: State, mut end: usize) -> Hit {
        // A terminal spans the entire live prefix. No extension can
        // start earlier and an equal start would end later.
        let head = &self.heads[self.state_index(state)];
        if head.terminal_len != 0 {
            return Hit::new(
                end - head.terminal_len as usize,
                end + self.tail.len(),
                head.id as usize,
            );
        }
        let hit = |state, end| {
            let id = self.longest(state);
            Hit::new(end - self.pattern_len(id), end, id)
        };
        let mut best = hit(state, end);
        // The current trie prefix is the longest suffix that can still
        // extend. Ties at the same start lose to the shorter, earlier hit.
        // One interval covers two depths. Rounding down cannot exclude a
        // longer prefix. A tie may cost one extra byte, then the next
        // interval tests the exact depth and the tie still cannot win.
        while end < bytes.len()
            && self
                .deeper
                .get((end - best.start - self.min_prefix) / 2)
                .is_some_and(|rows| rows.contains(&state))
        {
            state = self.next_state(state, bytes[end]);
            end += 1;
            if self.is_match(state) && self.accepts(bytes, end) {
                let candidate = hit(state, end);
                if candidate.start < best.start {
                    best = candidate;
                }
            }
        }
        if GENERAL {
            best.end += self.tail.len();
        }
        best
    }

    #[inline]
    pub(super) fn probe(&self, bytes: &[u8]) -> Option<(State, usize)> {
        let mut state = 0;
        for (i, &byte) in bytes.iter().enumerate() {
            state = self.next_state(state, byte);
            if self.is_match(state) {
                return Some((state, i + 1));
            }
        }
        None
    }

    // A root state with no earlier hit rules out the whole consumed
    // prefix, including matches crossing that point. Outside the first
    // and last probes, charge at most one transition per eight skipped bytes.
    pub(super) fn skip_impossible(&self, bytes: &[u8]) -> usize {
        let Some((backend, low, high)) = self.band else {
            return 0;
        };
        const LIMIT: usize = 64;
        let mut pos = 0;
        'seek: loop {
            let gap = backend.first_run(&bytes[pos..], low, high);
            let at = pos + gap;
            let rest = &bytes[at..];
            if rest.len() <= LIMIT {
                return self.probe(rest).map_or(bytes.len(), |_| at);
            }
            let budget = if pos == 0 { LIMIT } else { LIMIT.min(gap / 8) };
            let mut state = 0;
            for (i, &b) in rest[..budget].iter().enumerate() {
                state = self.next_state(state, b);
                if state == 0 {
                    pos = at + i + 1;
                    continue 'seek;
                }
                if self.is_match(state) {
                    break;
                }
            }
            return at;
        }
    }

    pub(super) fn earliest(&self, bytes: &[u8], start: usize) -> Option<Hit> {
        let (s, end) = self
            .scan(bytes, start, |s, end| ControlFlow::Break((s, end)))
            .break_value()?;
        Some(self.refine(bytes, s, end))
    }

    pub(super) fn find(&self, bytes: &[u8], start: usize) -> Option<Hit> {
        self.scan(bytes, start, |s, end| {
            let id = self.longest(s);
            ControlFlow::Break(Hit::new(
                end - self.pattern_len(id),
                end + self.tail.len(),
                id,
            ))
        })
        .break_value()
    }

    pub(super) fn occurrences<B>(
        &self,
        bytes: &[u8],
        start: usize,
        mut visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.scan(bytes, start, |s, end| {
            for id in self.outputs(s) {
                visit(id, end - self.pattern_len(id)..end + self.tail.len())?;
            }
            ControlFlow::Continue(())
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/dense.rs"]
mod tests;
