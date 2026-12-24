// Lanes own hits by end offset. On overflow, replay enough input to
// recover the DFA state but suppress matches owned by earlier blocks.
use std::mem::MaybeUninit;
use std::ops::{ControlFlow, Range};

use super::{Backend, Dfa, Index, dense::State};

pub(crate) const MIN_BLOCK_BYTES: usize = 4096;
pub(super) const MAX_OVERLAP_PATTERN: usize = 64;
const BLOCK: usize = 8192;
const CAPACITY: usize = 1024;
const MIN_LANE_BYTES: usize = 64;

// Group independent loads and avoid short-circuiting the four match checks.
// A lane can own a quarter of a long input or a complete batch document.
#[inline(always)]
pub(super) fn advance(dfa: &Dfa, states: &mut [State; 4], bytes: [u8; 4]) -> bool {
    *states = [
        dfa.next_state(states[0], bytes[0]),
        dfa.next_state(states[1], bytes[1]),
        dfa.next_state(states[2], bytes[2]),
        dfa.next_state(states[3], bytes[3]),
    ];
    dfa.is_match(states[0])
        | dfa.is_match(states[1])
        | dfa.is_match(states[2])
        | dfa.is_match(states[3])
}

// Ends are in 1..=BLOCK. Store end - 1 so all remaining bits
// are available for the pattern ID, including at the last byte.
const _: () = assert!(BLOCK.is_power_of_two());
const END_BITS: u32 = BLOCK.trailing_zeros();
const MAX_ID: usize = (u32::MAX >> END_BITS) as usize;
struct LaneHits {
    ids: [[MaybeUninit<u32>; CAPACITY]; 4],
    counts: [usize; 4],
}

impl LaneHits {
    fn empty() -> Self {
        Self {
            ids: [[MaybeUninit::uninit(); CAPACITY]; 4],
            counts: [0; 4],
        }
    }

    fn record(&mut self, dfa: &Dfa, state: State, lane: usize, end: usize) -> bool {
        for id in dfa.outputs(state) {
            if self.counts[lane] == CAPACITY {
                return false;
            }
            self.ids[lane][self.counts[lane]].write(((id as u32) << END_BITS) | (end - 1) as u32);
            self.counts[lane] += 1;
        }
        true
    }

    fn iter(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.ids.iter().zip(self.counts).flat_map(|(ids, count)| {
            ids[..count].iter().map(|&hit| {
                // SAFETY: record initializes each slot before incrementing its lane count.
                let hit = unsafe { hit.assume_init() };
                ((hit >> END_BITS) as usize, (hit as usize & (BLOCK - 1)) + 1)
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
        let stride = rest.len().saturating_sub(overlap) / 4;
        let width = rest.len() - 3 * stride;
        let [a, b, c, d] = [0, 1, 2, 3].map(|lane| &rest[lane * stride..][..width]);
        let mut states = [0; 4];
        for i in 0..width {
            if advance(dfa, &mut states, [a[i], b[i], c[i], d[i]]) {
                let state = states.into_iter().find(|&s| dfa.is_match(s)).unwrap();
                return Some(dfa.longest(state));
            }
        }
        None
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
            return blocks.literal_ends(|id, end| hit(id, end - blocks.dfa.pattern_len(id)..end));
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
        if text.len() >= MIN_BLOCK_BYTES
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
            || dfa.patterns_len() > MAX_ID + 1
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
            let dense = |start: usize, stride: usize| {
                (0..4).all(|i| {
                    let at = start + i * stride;
                    let chunk = &bytes[at..at + 64];
                    dfa.candidate(chunk).is_some()
                })
            };
            if !dense(0, 64) && !dense(bytes.len() / 2, bytes.len() / 8) {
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

    // The packed ID path needs neither a pattern-length lookup nor a range.
    pub(crate) fn visit_ids<B>(
        &self,
        mut on_hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends::<false, B>(|id, _| on_hit(id))
    }

    // Packed literals need the first end per ID. Duplicates between
    // blocks are harmless, but groups with counts need every occurrence.
    pub(crate) fn literal_ends<B>(
        &self,
        hit: impl FnMut(usize, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends::<true, B>(hit)
    }

    fn visit_ends<const LITERALS: bool, B>(
        &self,
        mut on_hit: impl FnMut(usize, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut hits = LaneHits::empty();
        for begin in (0..self.bytes.len()).step_by(BLOCK) {
            let end = begin.saturating_add(BLOCK).min(self.bytes.len());
            if self.scan_block(begin, end, &mut hits) {
                for (id, offset) in hits.iter() {
                    let end = self.offset + begin + offset;
                    on_hit(id, end)?;
                }
            } else {
                if LITERALS && end - begin >= MIN_LANE_BYTES {
                    return self.replay_literals(begin, on_hit);
                }
                // A tiny tail or a counted rule needs ordinary ordered replay.
                let from = begin.saturating_sub(self.overlap);
                let base = self.offset + from;
                self.dfa.occurrences(&self.bytes[from..], 0, |id, span| {
                    if from + span.end > begin {
                        on_hit(id, base + span.end)?;
                    }
                    ControlFlow::Continue(())
                })?;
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
        let quarter = (end - begin) / 4;
        let initial = 0;
        let mut states = [initial; 4];
        // Warm each lane with preceding bytes to preserve boundary matches.
        for (lane, state) in states.iter_mut().enumerate() {
            let start = begin + lane * quarter;
            for &byte in &self.bytes[start.saturating_sub(self.overlap)..start] {
                *state = self.dfa.next_state(*state, byte);
            }
        }
        // Advance independent quarters together before handling the rare hits.
        let (a, rest) = self.bytes[begin..end].split_at(quarter);
        let (b, rest) = rest.split_at(quarter);
        let (c, rest) = rest.split_at(quarter);
        let (d, tail) = rest.split_at(quarter);
        hits.counts = [0; 4];
        for step in 0..quarter {
            if !advance(self.dfa, &mut states, [a[step], b[step], c[step], d[step]]) {
                continue;
            }
            for (lane, state) in states.iter().copied().enumerate() {
                if self.dfa.is_match(state)
                    && !hits.record(self.dfa, state, lane, lane * quarter + step + 1)
                {
                    return false;
                }
            }
        }
        for (i, &byte) in tail.iter().enumerate() {
            let state = self.dfa.next_state(states[3], byte);
            states[3] = state;
            if self.dfa.is_match(state) && !hits.record(self.dfa, state, 3, 4 * quarter + i + 1) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/lanes.rs"]
mod tests;
