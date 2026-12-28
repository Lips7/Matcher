// Lanes own hits by end offset. On overflow, replay enough input to
// recover the DFA state but suppress matches owned by earlier blocks.
use std::mem::MaybeUninit;
use std::ops::{ControlFlow, Range};

use super::{Backend, Dfa, Index, dense::State};

pub(crate) const MIN_BLOCK_BYTES: usize = 4096;
pub(super) const MAX_OVERLAP_PATTERN: usize = 64;
const BLOCK: usize = 8192;
// Long blocks can sustain more independent loads than a batch with
// frequent refills. Share the same 16 KiB hit budget across lanes.
const LANES: usize = 6;
const CAPACITY: usize = 2048 / LANES;
const MIN_LANE_BYTES: usize = 64;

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
        scan_lanes(dfa, rest, overlap, |states, _, _, _| {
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
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            return blocks
                .visit_ends::<true, B>(|id, end| hit(id, end - blocks.dfa.pattern_len(id)..end));
        }
        self.occurrences(text, hit)
    }

    // Keep serial early exit when the rule plan can prove a witness
    // during the scan. Otherwise ID queries can consume raw pattern IDs.
    pub(crate) fn group_ids<B>(
        &self,
        text: &str,
        early: bool,
        mut hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if !early
            && text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.blocks(text, true)
        {
            return blocks.visit_ids(hit);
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

    // Position collectors need every occurrence in end order. A witness
    // may retire after its first hit, before a whole block has been read.
    pub(crate) fn evidence<B>(
        &self,
        text: &str,
        early: bool,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if !early
            && text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.blocks(text, true)
        {
            return blocks.visit(hit);
        }
        self.occurrences(text, hit)
    }

    pub(crate) fn plain_blocks<'a>(&'a self, text: &'a str) -> Option<PlainBlocks<'a>> {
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
        if text.len() < MIN_BLOCK_BYTES
            || *max_len == 0
            || *max_len > MAX_OVERLAP_PATTERN
            || (!group && dfa.filtered())
        {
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
    pub(crate) fn visit<B>(
        &self,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends::<false, B>(|id, end| on_hit(id, end - self.dfa.pattern_len(id)..end))
    }

    // Rule groups counting occurrences need no ranges for ID queries.
    pub(crate) fn visit_ids<B>(
        &self,
        mut on_hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends::<false, B>(|id, _| on_hit(id))
    }

    // Packed literals need the first end per ID. Duplicates between
    // blocks are harmless, but groups with counts need every occurrence.
    fn visit_ends<const LITERALS: bool, B>(
        &self,
        mut on_hit: impl FnMut(usize, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut hits = LaneHits::empty();
        for begin in (0..self.bytes.len()).step_by(BLOCK) {
            let end = begin.saturating_add(BLOCK).min(self.bytes.len());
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
                        on_hit(id, end)?;
                    }
                }
            } else {
                if LITERALS && end - begin >= MIN_LANE_BYTES {
                    return self.replay_literals(begin, on_hit);
                }
                // A tiny tail or a counted rule needs ordinary ordered replay.
                let from = begin.saturating_sub(self.overlap);
                let base = self.offset + from;
                self.dfa.occurrences(
                    &self.bytes[from..],
                    0,
                    |_| true,
                    |id, span| {
                        if from + span.end > begin {
                            on_hit(id, base + span.end)?;
                        }
                        ControlFlow::Continue(())
                    },
                )?;
                break;
            }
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
        scan_lanes(
            self.dfa,
            &self.bytes[start..end],
            self.overlap,
            |states, stride, overlap, step| {
                for (lane, state) in states.iter().copied().enumerate() {
                    // Only lane zero owns its prefix. Exclude bytes from the
                    // previous block as well, including when the stride is zero.
                    if !self.dfa.is_match(state) || (lane != 0 && step < overlap) {
                        continue;
                    }
                    let pos = start + lane * stride + step + 1;
                    if pos > begin && !hits.record(state, lane, pos - begin) {
                        return ControlFlow::Break(());
                    }
                }
                ControlFlow::Continue(())
            },
        )
        .is_continue()
    }
}

// Round the overlap up so equal-width lanes cover the entire slice.
// Warm-up transitions run in parallel and the last lane ends at bytes.len().
#[inline(never)]
fn scan_lanes<B>(
    dfa: &Dfa,
    bytes: &[u8],
    overlap: usize,
    mut hit: impl FnMut(&[State; LANES], usize, usize, usize) -> ControlFlow<B>,
) -> ControlFlow<B> {
    let stride = bytes.len().saturating_sub(overlap) / LANES;
    let width = bytes.len() - (LANES - 1) * stride;
    let lanes: [&[u8]; LANES] = std::array::from_fn(|i| &bytes[i * stride..][..width]);
    let mut states = [0; LANES];
    #[expect(clippy::needless_range_loop)]
    for step in 0..width {
        let mut matched = false;
        for i in 0..LANES {
            states[i] = dfa.next_state(states[i], lanes[i][step]);
            matched |= dfa.is_match(states[i]);
        }
        if matched {
            hit(&states, stride, width - stride, step)?;
        }
    }
    ControlFlow::Continue(())
}

#[cfg(test)]
#[path = "../../tests/unit/search/lanes.rs"]
mod tests;
