use super::Hit;
use std::ops::{ControlFlow, Range};

pub(crate) type State = u32;

pub(crate) struct Dfa {
    classes: [u8; 256],
    rows: Vec<u32>,
    shift: u32,
    first_match: u32,
    heads: Vec<Output>,
    patterns: Vec<Pattern>,
    min: usize,
    max: usize,
    starts: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Output {
    id: u32,
    len: u32,
    depth: u32,
}
struct Pattern {
    len: u32,
    suffix: u32,
}

const NONE: u32 = u32::MAX;

impl Dfa {
    pub(super) fn build(words: &[&str], folded: bool) -> Option<Self> {
        if words.is_empty() || words.len() >= NONE as usize {
            return None;
        }
        let mut order: Vec<_> = (0..words.len()).collect();
        if !words.is_sorted() {
            order.sort_unstable_by_key(|&i| (words[i], i));
        }
        let mut classes = [0; 256];
        let mut width = 1usize;
        let mut count = 1usize;
        let mut prev: &[u8] = &[];
        let mut starts = Vec::new();
        for &id in &order {
            let word = words[id].as_bytes();
            if word.is_empty() || (folded && word.iter().any(u8::is_ascii_uppercase)) {
                return None;
            }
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
        let width = width.next_power_of_two();
        let shift = width.trailing_zeros();
        let size = count.checked_mul(width)?;
        u32::try_from(size).ok()?;
        let mut rows = vec![0u32; size];
        let mut heads = vec![
            Output {
                id: NONE,
                len: 0,
                depth: 0
            };
            count
        ];
        let mut patterns: Vec<_> = words
            .iter()
            .map(|s| Pattern {
                len: s.len() as u32,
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
                    let b = words[order[i]].as_bytes()[depth];
                    i += 1;
                    while i < end && words[order[i]].as_bytes()[depth] == b {
                        i += 1;
                    }
                    let edge = row + classes[b as usize] as usize;
                    let fallback = rows[edge] as usize;
                    let mut output = heads[fallback >> shift].id;
                    let mut start = a;
                    while start < i && words[order[start]].len() == depth + 1 {
                        start += 1;
                    }
                    for &id in order[a..start].iter().rev() {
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
                        hi
                    };
                    heads[child >> shift] = Output {
                        id: output,
                        len: if output == NONE {
                            0
                        } else {
                            patterns[output as usize].len
                        },
                        depth: (depth + 1) as u32,
                    };
                    rows[edge] = child as u32;
                    next.push((start, i, child, fallback));
                }
            }
            level.clear();
            std::mem::swap(&mut level, &mut next);
            depth += 1;
        }
        debug_assert_eq!(lo, hi);
        Some(Self {
            classes,
            rows,
            shift,
            first_match: hi as u32,
            heads,
            patterns,
            min: words.iter().map(|s| s.len()).min()?,
            max: words.iter().map(|s| s.len()).max()?,
            starts,
        })
    }

    #[inline]
    pub(crate) fn next_state(&self, state: State, b: u8) -> State {
        self.rows[state as usize + self.classes[b as usize] as usize]
    }

    #[inline]
    pub(crate) fn is_match(&self, state: State) -> bool {
        state >= self.first_match
    }

    pub(crate) fn pattern_len(&self, id: usize) -> usize {
        self.patterns[id].len as usize
    }

    pub(crate) fn max_pattern_len(&self) -> usize {
        self.max
    }

    pub(super) fn min_pattern_len(&self) -> usize {
        self.min
    }

    pub(super) fn patterns_len(&self) -> usize {
        self.patterns.len()
    }

    pub(super) fn filtered(&self) -> bool {
        !self.starts.is_empty()
    }

    pub(super) fn candidate(&self, bytes: &[u8]) -> Option<usize> {
        match *self.starts.as_slice() {
            [a] => memchr::memchr(a, bytes),
            [a, b] => memchr::memchr2(a, b, bytes),
            [a, b, c] => memchr::memchr3(a, b, c, bytes),
            _ => Some(0),
        }
    }

    #[inline]
    pub(crate) fn outputs(&self, state: State) -> impl Iterator<Item = usize> + '_ {
        let mut id = self.heads[(state >> self.shift) as usize].id;
        std::iter::from_fn(move || {
            if id == NONE {
                return None;
            }
            let current = id as usize;
            id = self.patterns[id as usize].suffix;
            Some(current)
        })
    }

    pub(super) fn longest(&self, state: State) -> usize {
        self.heads[(state >> self.shift) as usize].id as usize
    }

    #[inline]
    fn scan<B>(
        &self,
        bytes: &[u8],
        start: usize,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut pos = start;
        let mut state = 0;
        if !self.filtered() {
            for (offset, &b) in bytes[pos..].iter().enumerate() {
                state = self.next_state(state, b);
                if self.is_match(state) {
                    visit(state, pos + offset + 1)?;
                }
            }
        } else {
            while pos < bytes.len() {
                if state == 0 {
                    let Some(skip) = self.candidate(&bytes[pos..]) else {
                        break;
                    };
                    pos += skip;
                }
                state = self.next_state(state, bytes[pos]);
                pos += 1;
                if self.is_match(state) {
                    visit(state, pos)?;
                }
            }
        }
        ControlFlow::Continue(())
    }

    #[inline]
    pub(super) fn refine(&self, bytes: &[u8], mut state: State, mut end: usize) -> Hit {
        let hit = |state, end| {
            let h = self.heads[(state >> self.shift) as usize];
            Hit::new(end - h.len as usize, end, h.id as usize)
        };
        let mut best = hit(state, end);
        // The current trie prefix is the longest suffix that can still
        // extend. Ties at the same start lose to the shorter, earlier hit.
        while end < bytes.len()
            && (self.heads[(state >> self.shift) as usize].depth as usize) > end - best.start
        {
            state = self.next_state(state, bytes[end]);
            end += 1;
            if self.is_match(state) {
                let candidate = hit(state, end);
                if candidate.start < best.start {
                    best = candidate;
                }
            }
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

    pub(super) fn earliest(&self, bytes: &[u8], start: usize) -> Option<Hit> {
        let (s, end) = self
            .scan(bytes, start, |s, end| ControlFlow::Break((s, end)))
            .break_value()?;
        Some(self.refine(bytes, s, end))
    }

    pub(super) fn find(&self, bytes: &[u8], start: usize) -> Option<Hit> {
        self.scan(bytes, start, |s, end| {
            let id = self.longest(s);
            ControlFlow::Break(Hit::new(end - self.pattern_len(id), end, id))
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
                visit(id, end - self.pattern_len(id)..end)?;
            }
            ControlFlow::Continue(())
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/dense.rs"]
mod tests;
