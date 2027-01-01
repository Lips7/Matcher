// Lanes own hits by end offset. On overflow, replay enough input to
// recover the DFA state but suppress matches owned by earlier blocks.
use std::mem::MaybeUninit;
use std::ops::{ControlFlow, Range};

use super::{
    Backend, Dfa, Index,
    dense::{State, Table},
};

pub(crate) const MIN_BLOCK_BYTES: usize = 4096;
pub(crate) const MAX_OVERLAP_PATTERN: usize = 64;
const BLOCK: usize = 8192;
// Long blocks can sustain more independent loads than a batch with
// frequent refills. Share the same 16 KiB hit budget across lanes.
const LANES: usize = 6;
const SHORT_LANES: usize = 4;
// A full expression scan can use a partial block once the view
// provides one maximum pattern width per lane.
pub(crate) const MIN_EVIDENCE_BYTES: usize = LANES * MAX_OVERLAP_PATTERN;
const CAPACITY: usize = 2048 / LANES;
const MIN_LANE_BYTES: usize = 64;

// Choose how soon to deliver evidence, without changing which ends are owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdScan {
    // A single term may suffice.
    Immediate,
    // A conjunction may settle after the first small block.
    Progressive,
    // No early proof is possible.
    Buffered,
}

// Defer output-chain traversal until the block is known to fit. One
// accepting state may produce several IDs, all with the same end.
struct LaneHits {
    states: [[MaybeUninit<(State, u32)>; CAPACITY]; LANES],
    counts: [usize; LANES],
}

impl LaneHits {
    fn empty() -> Self {
        Self {
            states: [[MaybeUninit::uninit(); CAPACITY]; LANES],
            counts: [0; LANES],
        }
    }

    fn record(&mut self, state: State, lane: usize, end: usize) -> bool {
        let count = &mut self.counts[lane];
        if *count == CAPACITY {
            return false;
        }
        self.states[lane][*count].write((state, end as u32));
        *count += 1;
        true
    }

    fn iter(&self) -> impl Iterator<Item = (State, u32)> + '_ {
        self.states
            .iter()
            .zip(self.counts)
            .flat_map(|(states, count)| {
                states[..count].iter().map(|&hit| {
                    // SAFETY: record initializes each slot before incrementing its lane count.
                    unsafe { hit.assume_init() }
                })
            })
    }
}

pub(crate) struct PlainBlocks<'a> {
    dfa: &'a Dfa,
    bytes: &'a [u8],
    overlap: usize,
    pub(super) offset: usize,
}

impl Index {
    // Only use lanes when any witness is sufficient. Retain selective
    // prefilters and the normal search on small views.
    #[inline]
    pub(crate) fn any_pattern(&self, text: &str) -> Option<usize> {
        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            self.witness_tail(blocks.bytes, 0)
        } else {
            self.first_pattern(text)
        }
    }

    // Any occurrence suffices. Equal-sized windows overlap by at least
    // max_len - 1 bytes, so each possible match fits entirely in one lane.
    pub(super) fn witness_tail(&self, bytes: &[u8], checked: usize) -> Option<usize> {
        let Self::Automaton {
            index: Backend::Dfa(dfa),
            max_len,
            ..
        } = self
        else {
            unreachable!("independent lanes require a DFA")
        };
        let overlap = max_len - 1;
        let rest = &bytes[checked.saturating_sub(overlap)..];
        // A witness can come from any lane, including its overlap.
        scan_lanes::<LANES, _, _>(dfa, rest, overlap, |states, _| {
            let state = states.iter().copied().find(|&s| dfa.is_match(s)).unwrap();
            ControlFlow::Break(dfa.longest(state))
        })
        .break_value()
    }

    // Split only at changes of alphabet. No pattern can cross the cut.
    pub(crate) fn visit_mixed(
        &self,
        ascii: &Self,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let bytes = text.as_bytes();
        let mut start = 0;
        let mut pos = 0;
        while pos + 64 <= bytes.len() {
            let mut left = pos;
            while pos + 64 <= bytes.len() && bytes[pos..pos + 64].is_ascii() {
                pos += 64;
            }
            if pos - left >= MIN_BLOCK_BYTES {
                while left > start && bytes[left - 1].is_ascii() {
                    left -= 1;
                }
                while pos < bytes.len() && bytes[pos].is_ascii() {
                    pos += 1;
                }
                self.occurrences(&text[start..left], |id, r| {
                    hit(id, start + r.start..start + r.end)
                })?;
                ascii.exhaustive(&text[left..pos], |id, r| {
                    hit(id, left + r.start..left + r.end)
                })?;
                start = pos;
            }
            pos += 64;
        }
        self.occurrences(&text[start..], |id, r| {
            hit(id, start + r.start..start + r.end)
        })
    }

    #[inline]
    pub(crate) fn exhaustive<B>(
        &self,
        text: &str,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.distinct(text, |_| true, hit)
    }

    // Only for whole literal scans. Seeing a pattern again proves that
    // its entire fixed suffix chain has already been delivered. A partial
    // scan elsewhere (e.g. an anchor filter) cannot supply that proof.
    #[inline]
    pub(crate) fn distinct<B>(
        &self,
        text: &str,
        mut fresh: impl FnMut(usize) -> bool,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if text.len() >= 2 * MIN_LANE_BYTES
            && let Some(blocks) = self.blocks(text, false)
        {
            return blocks.visit_ends::<true, B>(false, fresh, |id, end| {
                hit(id, end - blocks.dfa.pattern_len(id)..end)
            });
        }
        if let Self::Automaton { index, start, .. } = self {
            let Some(start) = start.offset(text) else {
                return ControlFlow::Continue(());
            };
            return index.occurrences(text.as_bytes(), start, fresh, hit);
        }
        self.occurrences(text, |id, span| {
            if fresh(id) {
                hit(id, span)?;
            }
            ControlFlow::Continue(())
        })
    }

    // Small presence proofs can consume hits as the lanes accept.
    // Counted proofs benefit from keeping counter updates out of the loop.
    pub(crate) fn presence<B>(
        &self,
        text: &str,
        early: bool,
        hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.group_ids(text, early || text.len() < MIN_EVIDENCE_BYTES, hit)
    }

    // Group IDs need each occurrence once, in any order.
    // Deliver accepting lanes immediately, including for counted anchors.
    pub(crate) fn group_ids<B>(
        &self,
        text: &str,
        early: bool,
        hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let delivery = if early {
            IdScan::Immediate
        } else {
            IdScan::Buffered
        };
        self.scan_ids(text, delivery, hit)
    }
    pub(crate) fn scan_ids<B>(
        &self,
        text: &str,
        delivery: IdScan,
        mut hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if delivery != IdScan::Immediate
            && let Some(blocks) = self.blocks(text, true)
        {
            return blocks.visit_ids(delivery == IdScan::Progressive, hit);
        }
        if let Some((dfa, start)) = self.dense_index() {
            let Some(start) = start.offset(text) else {
                return ControlFlow::Continue(());
            };
            let bytes = &text.as_bytes()[start..];
            if dfa.can_split(bytes.len()) {
                let overlap = dfa.max_pattern_len() - 1;
                let (stride, width) = layout::<SHORT_LANES>(bytes.len(), overlap);
                return scan_lanes::<SHORT_LANES, _, _>(dfa, bytes, overlap, |states, step| {
                    // A preceding lane owns every end in the warm-up overlap.
                    for (lane, &state) in states.iter().enumerate() {
                        if dfa.is_match(state) && (lane == 0 || step >= width - stride) {
                            for id in dfa.outputs(state) {
                                hit(id)?;
                            }
                        }
                    }
                    ControlFlow::Continue(())
                });
            }
            return dfa.occurrences(bytes, 0, |_| true, |id, _| hit(id));
        }
        self.occurrences(text, |id, _| hit(id))
    }

    pub(crate) fn group_hits<B>(
        &self,
        text: &str,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.evidence(text, false, hit)
    }

    // Each counter needs end order. For independent prefix probes the
    // compiler proved this separately for each spelling. A witness may
    // retire after its first hit, before a whole block has been read.
    pub(crate) fn evidence<B>(
        &self,
        text: &str,
        early: bool,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if !early && let Some(blocks) = self.blocks(text, true) {
            return blocks.visit(hit);
        }
        self.occurrences(text, hit)
    }

    pub(crate) fn plain_blocks<'a>(&'a self, text: &'a str) -> Option<PlainBlocks<'a>> {
        if text.len() < MIN_BLOCK_BYTES {
            return None;
        }
        self.blocks(text, false)
    }

    fn blocks<'a>(&'a self, text: &'a str, group: bool) -> Option<PlainBlocks<'a>> {
        let Self::Automaton {
            index: Backend::Dfa(dfa),
            start,
            max_len,
            ..
        } = self
        else {
            return None;
        };
        if *max_len == 0 || *max_len > MAX_OVERLAP_PATTERN || (!group && dfa.filtered()) {
            return None;
        }
        if group {
            // A shorter full scan can still amortize the overlap when
            // each lane has room for two actual pattern widths.
            if text.len() < MIN_EVIDENCE_BYTES
                && (text.len() < 2 * MIN_LANE_BYTES || *max_len > text.len() / (2 * LANES))
            {
                return None;
            }
        } else if text.len() < MIN_BLOCK_BYTES
            && (*max_len > text.len() / (2 * LANES)
                || dfa.patterns_len() <= text.len() / SHORT_LANES)
        {
            // The ordered scanner can retire in its first lane. Buffer
            // shorter inputs only when the dictionary exceeds that lane's
            // byte count and each block lane has two pattern widths.
            return None;
        }
        let bytes = match start.offset(text) {
            Some(start) => &text.as_bytes()[start..],
            None => &[],
        };
        // Sample prefilter candidates, including unsuccessful partial matches.
        // Avoid filling lane buffers for early-exiting plain dictionaries.
        if dfa.filtered() {
            if bytes.len() < MIN_BLOCK_BYTES {
                return None;
            }
            // A shared prefix can skip straight to a single local burst.
            // Judge density against the full text, before the skip.
            let sample = text.as_bytes();
            let dense = |start: usize, stride: usize| {
                (0..4).all(|i| {
                    let at = start + i * stride;
                    let chunk = &sample[at..at + 64];
                    dfa.candidate(chunk).is_some()
                })
            };
            if !dense(0, 64) && !dense(sample.len() / 2, sample.len() / 8) {
                return None;
            }
        }
        Some(PlainBlocks {
            dfa,
            bytes,
            overlap: max_len - 1,
            offset: text.len() - bytes.len(),
        })
    }
}

impl PlainBlocks<'_> {
    // Only idempotent consumers may see the same end from two lanes.
    // Every reported span is real, even in the overlapping prefix.
    pub(crate) fn unordered_spans<B>(
        &self,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if self.bytes.len() < MIN_BLOCK_BYTES {
            return self.visit(hit);
        }
        // Deliver a buffered window at each end before streaming the
        // middle. A dense header alone is weak evidence about the body.
        let window = MIN_EVIDENCE_BYTES;
        let mut busy = |offset| {
            let part = Self {
                bytes: &self.bytes[offset..offset + window],
                offset: self.offset + offset,
                ..*self
            };
            let mut count = 0;
            part.visit(|id, span| {
                count += 1;
                hit(id, span)
            })?;
            ControlFlow::Continue(count >= window / 16)
        };
        // Overlap both cuts to recover crossing words. Any repeated
        // hits here or at lane seams merge into the same mask bits.
        let mut tail = Self {
            bytes: &self.bytes[window - self.overlap..],
            offset: self.offset + window - self.overlap,
            ..*self
        };
        if !busy(0)? {
            return tail.visit(hit);
        }
        let last = self.bytes.len() - window;
        let stream = busy(last)?;
        tail.bytes = &self.bytes[window - self.overlap..last + self.overlap];
        if !stream {
            return tail.visit(hit);
        }
        let dfa = tail.dfa;
        let (stride, _) = layout::<LANES>(tail.bytes.len(), tail.overlap);
        scan_lanes::<LANES, _, _>(dfa, tail.bytes, tail.overlap, |states, step| {
            for (lane, &state) in states.iter().enumerate() {
                if dfa.is_match(state) {
                    let end = tail.offset + lane * stride + step + 1;
                    for id in dfa.outputs(state) {
                        hit(id, end - dfa.pattern_len(id)..end)?;
                    }
                }
            }
            ControlFlow::Continue(())
        })
    }

    pub(crate) fn visit<B>(
        &self,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends::<false, B>(
            false,
            |_| true,
            |id, end| on_hit(id, end - self.dfa.pattern_len(id)..end),
        )
    }

    // Rule groups counting occurrences need no ranges for ID queries.
    pub(crate) fn visit_ids<B>(
        &self,
        early: bool,
        mut on_hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends::<false, B>(early, |_| true, |id, _| on_hit(id))
    }

    // Packed literals need the first end per ID. Duplicates between
    // blocks are harmless, but groups with counts need every occurrence.
    // Keep the lane buffer and its stack probes out of shorter scans.
    #[inline(never)]
    fn visit_ends<const LITERALS: bool, B>(
        &self,
        early: bool,
        mut fresh: impl FnMut(usize) -> bool,
        mut on_hit: impl FnMut(usize, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut hits = LaneHits::empty();
        // Flush a small prefix once for possible conjunctions. After a miss
        // amortize overlap across full blocks, just as for exhaustive queries.
        let mut block = if early && self.bytes.len() >= 2 * MIN_EVIDENCE_BYTES {
            MIN_EVIDENCE_BYTES
        } else {
            BLOCK
        };
        let mut begin: usize = 0;
        while begin < self.bytes.len() {
            let end = begin.saturating_add(block).min(self.bytes.len());
            if self.scan_block(begin, end, &mut hits) {
                let mut previous = 0;
                for (state, offset) in hits.iter() {
                    // Later visits to this state cannot improve a literal's
                    // first span. Counted groups still need every occurrence.
                    if LITERALS && previous == state {
                        continue;
                    }
                    previous = state;
                    let end = self.offset + begin + offset as usize;
                    for id in self.dfa.outputs(state) {
                        if !fresh(id) {
                            break;
                        }
                        on_hit(id, end)?;
                    }
                }
            } else {
                if LITERALS && end - begin >= MIN_LANE_BYTES {
                    return self.replay_literals(begin, |id, end| {
                        if fresh(id) {
                            on_hit(id, end)?;
                        }
                        ControlFlow::Continue(())
                    });
                }
                // A tiny tail or a counted rule needs ordinary ordered replay.
                let from = begin.saturating_sub(self.overlap);
                let base = self.offset + from;
                self.dfa.occurrences(
                    &self.bytes[from..],
                    0,
                    |_| true,
                    |id, span| {
                        if from + span.end > begin && fresh(id) {
                            on_hit(id, base + span.end)?;
                        }
                        ControlFlow::Continue(())
                    },
                )?;
                break;
            }
            begin = end;
            block = BLOCK;
        }
        ControlFlow::Continue(())
    }

    // A full lane signals dense output. Replay in end order and report
    // each literal at most once across the remaining blocks.
    #[inline(never)]
    fn replay_literals<B>(
        &self,
        begin: usize,
        mut hit: impl FnMut(usize, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut seen = vec![0u64; self.dfa.patterns_len().div_ceil(64)];
        let mut state = 0;
        for &byte in &self.bytes[begin.saturating_sub(self.overlap)..begin] {
            state = self.dfa.next_state(state, byte);
        }
        let mut previous = 0;
        for (i, &byte) in self.bytes[begin..].iter().enumerate() {
            state = self.dfa.next_state(state, byte);
            if self.dfa.is_match(state) && state != previous {
                previous = state;
                for id in self.dfa.outputs(state) {
                    let bit = 1u64 << (id % 64);
                    let word = &mut seen[id / 64];
                    // The suffix chain after this ID is fixed. An earlier
                    // visit therefore covered all remaining outputs too.
                    if *word & bit != 0 {
                        break;
                    }
                    *word |= bit;
                    hit(id, self.offset + begin + i + 1)?;
                }
            }
        }
        ControlFlow::Continue(())
    }

    fn scan_block(&self, begin: usize, end: usize, hits: &mut LaneHits) -> bool {
        // A prefix filter can leave a tiny suffix. Use the ordered
        // iterator from here without repeating the prefix search.
        if end - begin < MIN_LANE_BYTES {
            return false;
        }
        let start = begin.saturating_sub(self.overlap);
        hits.counts.fill(0);
        let bytes = &self.bytes[start..end];
        let (stride, width) = layout::<LANES>(bytes.len(), self.overlap);
        scan_lanes::<LANES, _, _>(self.dfa, bytes, self.overlap, |states, step| {
            for (lane, state) in states.iter().copied().enumerate() {
                // Only lane zero owns its prefix. Exclude bytes from the
                // previous block as well, including when the stride is zero.
                if !self.dfa.is_match(state) || (lane != 0 && step < width - stride) {
                    continue;
                }
                let pos = start + lane * stride + step + 1;
                if pos > begin && !hits.record(state, lane, pos - begin) {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        })
        .is_continue()
    }
}

impl Dfa {
    fn race<const N: usize>(&self, bytes: &[u8], checked: usize) -> Option<(State, usize)> {
        let overlap = self.max_pattern_len() - 1;
        let offset = checked.saturating_sub(overlap);
        let rest = &bytes[offset..];
        let (stride, _) = layout::<N>(rest.len(), overlap);
        scan_lanes::<N, _, _>(self, rest, overlap, |states, step| {
            let lane = states.iter().position(|&s| self.is_match(s)).unwrap();
            ControlFlow::Break((states[lane], offset + lane * stride + step + 1))
        })
        .break_value()
    }

    // Search the final cache line first. Keep the overlap on both
    // sides so every crossing literal fits in one of the two scans.
    #[inline(never)]
    pub(super) fn witness_middle(&self, bytes: &[u8], checked: usize) -> Option<(State, usize)> {
        let tail = bytes.len() - MAX_OVERLAP_PATTERN;
        let end = tail + (self.max_pattern_len() - 1);
        self.race::<SHORT_LANES>(bytes, end)
            .or_else(|| self.race::<SHORT_LANES>(&bytes[..end], checked))
    }

    // Select a suffix containing a witness for the batch drain. Replaying
    // at most one pattern width restores both the hit and its row offset.
    pub(super) fn witness_suffix<'a>(&self, bytes: &'a [u8], checked: usize) -> &'a [u8] {
        self.race::<LANES>(bytes, checked).map_or(&[], |(_, end)| {
            &bytes[end.saturating_sub(self.max_pattern_len())..]
        })
    }
}

// Round the overlap up so equal-width lanes cover the entire slice.
// Warm-up transitions run in parallel and the last lane ends at len.
#[inline]
fn layout<const N: usize>(len: usize, overlap: usize) -> (usize, usize) {
    let stride = len.saturating_sub(overlap) / N;
    (stride, len - (N - 1) * stride)
}

#[inline(never)]
fn scan_lanes<const N: usize, const GENERAL: bool, B>(
    dfa: &Table<GENERAL>,
    bytes: &[u8],
    overlap: usize,
    mut hit: impl FnMut(&[State; N], usize) -> ControlFlow<B>,
) -> ControlFlow<B> {
    debug_assert!(!GENERAL);
    let (stride, width) = layout::<N>(bytes.len(), overlap);
    let lanes: [&[u8]; N] = std::array::from_fn(|i| &bytes[i * stride..][..width]);
    let mut cursors = [dfa.cursor(); N];
    #[expect(clippy::needless_range_loop)]
    for step in 0..width {
        let mut states = [0; N];
        let mut matched = false;
        for i in 0..N {
            states[i] = cursors[i].advance(lanes[i][step]);
            matched |= dfa.is_match(states[i]);
        }
        if matched {
            hit(&states, step)?;
        }
    }
    ControlFlow::Continue(())
}

impl<const GENERAL: bool> Table<GENERAL> {
    // Bound warm-up to one pattern width per lane.
    #[inline]
    pub(super) fn can_split(&self, len: usize) -> bool {
        !GENERAL && len >= 64 && self.max_pattern_len() <= len / SHORT_LANES && !self.filtered()
    }

    // Deliver the first lane immediately. Buffer only steps with a match
    // in a later lane and drain them in end order. Dense output switches
    // to serial scanning with bounded replay and no per-query allocation.
    #[inline(never)]
    pub(super) fn ordered<B>(
        &self,
        bytes: &[u8],
        start: usize,
        visit: &mut dyn FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        const N: usize = SHORT_LANES;
        debug_assert!(!GENERAL);
        let bytes = &bytes[start..];
        let overlap = self.max_pattern_len() - 1;
        let (stride, width) = layout::<N>(bytes.len(), overlap);
        // Reuse the per-lane report budget. Sparse scans and first hits
        // leave the unused part of the buffer untouched.
        let mut columns = [MaybeUninit::<([State; N], usize)>::uninit(); CAPACITY];
        let mut count = 0;
        enum Stop<B> {
            Done(B),
            Replay(usize),
        }
        let result = scan_lanes::<N, _, _>(self, bytes, overlap, |states, step| {
            if self.is_match(states[0]) {
                visit(states[0], start + step + 1).map_break(Stop::Done)?;
            }
            if step >= width - stride && states[1..].iter().any(|&s| self.is_match(s)) {
                let Some(slot) = columns.get_mut(count) else {
                    return ControlFlow::Break(Stop::Replay(step + 1));
                };
                slot.write((*states, step));
                count += 1;
            }
            ControlFlow::Continue(())
        });
        match result {
            ControlFlow::Break(Stop::Done(value)) => return ControlFlow::Break(value),
            ControlFlow::Break(Stop::Replay(done)) => {
                // Only the first lane has delivered hits, through byte done.
                // Restore the live prefix, then visit each remaining end once.
                let mut cursor = self.cursor();
                for &b in &bytes[done.saturating_sub(overlap)..done] {
                    cursor.advance(b);
                }
                for (i, &b) in bytes[done..].iter().enumerate() {
                    let state = cursor.advance(b);
                    if self.is_match(state) {
                        visit(state, start + done + i + 1)?;
                    }
                }
            }
            ControlFlow::Continue(()) => {
                for lane in 1..N {
                    let base = start + lane * stride;
                    for entry in &columns[..count] {
                        // SAFETY: count includes only columns written before the increment.
                        let (states, step) = unsafe { entry.assume_init() };
                        if self.is_match(states[lane]) {
                            visit(states[lane], base + step + 1)?;
                        }
                    }
                }
            }
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/lanes.rs"]
mod tests;
