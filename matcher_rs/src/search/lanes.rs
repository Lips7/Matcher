// Lanes own hits by end offset. On overflow, replay enough input to
// recover the DFA state but suppress matches owned by earlier blocks.
use std::mem::MaybeUninit;
use std::ops::{ControlFlow, Range};

use aho_corasick::{
    Anchored, Input, PatternID,
    automaton::{Automaton, StateID},
    dfa::DFA,
};

use super::{Backend, Index};

pub(crate) const MIN_BLOCK_BYTES: usize = 4096;
const MAX_OVERLAP_PATTERN: usize = 64;
const BLOCK: usize = 8192;
const CAPACITY: usize = 512;

// Group independent loads and avoid short-circuiting the four match checks.
// A lane can own a quarter of a long input or a complete batch document.
#[inline(always)]
pub(super) fn advance(dfa: &DFA, states: &mut [StateID; 4], bytes: [u8; 4]) -> bool {
    *states = [
        dfa.next_state(Anchored::No, states[0], bytes[0]),
        dfa.next_state(Anchored::No, states[1], bytes[1]),
        dfa.next_state(Anchored::No, states[2], bytes[2]),
        dfa.next_state(Anchored::No, states[3], bytes[3]),
    ];
    dfa.is_match(states[0])
        | dfa.is_match(states[1])
        | dfa.is_match(states[2])
        | dfa.is_match(states[3])
}

// Upper 16 bits hold the pattern ID and lower 16 the end within the block.
// Keeping a single word per hit also bounds the stack cost for ID queries.
const _: () = assert!(BLOCK <= u16::MAX as usize);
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

    fn record(&mut self, dfa: &DFA, state: StateID, lane: usize, end: usize) -> bool {
        for m in 0..dfa.match_len(state) {
            if self.counts[lane] == CAPACITY {
                return false;
            }
            self.ids[lane][self.counts[lane]]
                .write((dfa.match_pattern(state, m).as_u32() << 16) | end as u32);
            self.counts[lane] += 1;
        }
        true
    }

    fn iter(&self) -> impl Iterator<Item = (PatternID, usize)> + '_ {
        self.ids.iter().zip(self.counts).flat_map(|(ids, count)| {
            ids[..count].iter().map(|&hit| {
                // SAFETY: record initializes each slot before incrementing its lane count.
                let hit = unsafe { hit.assume_init() };
                (PatternID::must((hit >> 16) as usize), hit as u16 as usize)
            })
        })
    }
}

pub(crate) struct PlainBlocks<'a> {
    dfa: &'a DFA,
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
            observe!(BlockCalls);
            observe!(BlockInputBytes, blocks.bytes.len());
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
            unreachable!("early indexes require a DFA")
        };
        let overlap = max_len - 1;
        let rest = &bytes[checked.saturating_sub(overlap)..];
        let stride = rest.len().saturating_sub(overlap) / 4;
        let width = rest.len() - 3 * stride;
        let [a, b, c, d] = [0, 1, 2, 3].map(|lane| &rest[lane * stride..][..width]);
        let mut states = [dfa.start_state(Anchored::No).expect("unanchored DFA"); 4];
        for i in 0..width {
            if advance(dfa, &mut states, [a[i], b[i], c[i], d[i]]) {
                let state = states.into_iter().find(|&s| dfa.is_match(s)).unwrap();
                return Some(dfa.match_pattern(state, 0).as_usize());
            }
        }
        None
    }

    pub(crate) fn ascii_lanes(&self, literals: &[&str]) -> Option<Box<Self>> {
        if !matches!(self, Self::Charwise(i) if i.ascii_start()) {
            return None;
        }
        // Sorted ASCII patterns form a prefix, preserving pattern IDs.
        // No literal may straddle an ASCII/non-ASCII boundary.
        let split = literals.partition_point(|s| s.as_bytes()[0].is_ascii());
        let (ascii, other) = literals.split_at(split);
        if !ascii
            .iter()
            .all(|s| s.is_ascii() && s.len() <= MAX_OVERLAP_PATTERN)
            || other.iter().any(|s| s.bytes().any(|b| b.is_ascii()))
            || super::plan::select(ascii) != super::plan::Plan::Dfa
        {
            return None;
        }
        let index = Self::direct_dfa(ascii, false)?;
        index.batch_dfa()?;
        Some(Box::new(index))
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
        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            return blocks.visit(hit);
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
            || dfa.patterns_len() > u16::MAX as usize + 1
            || (!group && dfa.prefilter().is_some())
        {
            return None;
        }
        let bytes = match start.offset(text) {
            Some(start) => &text.as_bytes()[start..],
            None => &[],
        };
        // Sample prefilter candidates, including unsuccessful partial matches.
        // Avoid filling lane buffers for early-exiting plain dictionaries.
        if let Some(filter) = dfa.prefilter() {
            if bytes.len() < MIN_BLOCK_BYTES {
                return None;
            }
            let dense = |start: usize, stride: usize| {
                (0..4).all(|i| {
                    let at = start + i * stride;
                    let chunk = &bytes[at..at + 64];
                    filter
                        .find_in(chunk, (0..chunk.len()).into())
                        .into_option()
                        .is_some()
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
        self.visit_ends(|id, end| on_hit(id.as_usize(), end - self.dfa.pattern_len(id)..end))
    }

    // The packed ID path needs neither a pattern-length lookup nor a range.
    pub(crate) fn visit_ids<B>(
        &self,
        mut on_hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_ends(|id, _| on_hit(id.as_usize()))
    }

    fn visit_ends<B>(
        &self,
        mut on_hit: impl FnMut(PatternID, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        observe!(BlockCalls);
        observe!(BlockInputBytes, self.bytes.len());
        let mut hits = LaneHits::empty();
        for begin in (0..self.bytes.len()).step_by(BLOCK) {
            let end = begin.saturating_add(BLOCK).min(self.bytes.len());
            if self.scan_block(begin, end, &mut hits) {
                for (id, offset) in hits.iter() {
                    let end = self.offset + begin + offset;
                    on_hit(id, end)?;
                }
            } else {
                observe!(BlockFallbacks);
                // Continue from this block using the ordinary ordered iterator.
                let from = begin.saturating_sub(self.overlap);
                let hits = self
                    .dfa
                    .try_find_overlapping_iter(Input::new(&self.bytes[from..]))
                    .expect("standard DFA");
                let base = self.offset + from;
                for hit in hits {
                    if from + hit.end() > begin {
                        on_hit(hit.pattern(), base + hit.end())?;
                    }
                }
                break;
            }
        }
        ControlFlow::Continue(())
    }

    fn scan_block(&self, begin: usize, end: usize, hits: &mut LaneHits) -> bool {
        // A prefix filter can leave a tiny suffix. Use the ordered
        // iterator from here without repeating the prefix search.
        if end - begin < 64 {
            return false;
        }
        let quarter = (end - begin) / 4;
        let initial = self.dfa.start_state(Anchored::No).expect("unanchored DFA");
        let mut states = [initial; 4];
        // Warm each lane with preceding bytes to preserve boundary matches.
        for (lane, state) in states.iter_mut().enumerate() {
            let start = begin + lane * quarter;
            for &byte in &self.bytes[start.saturating_sub(self.overlap)..start] {
                *state = self.dfa.next_state(Anchored::No, *state, byte);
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
            let state = self.dfa.next_state(Anchored::No, states[3], byte);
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
