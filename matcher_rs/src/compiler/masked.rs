use std::ops::ControlFlow;

use super::Group;
use crate::{search::Index, syntax::UNCONDITIONAL};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RuleMasks {
    // Indexed by pattern ID. The fourth lane contains all veto subscribers.
    patterns: Vec<[u64; 4]>,
    initial: [u64; 4],
    no_veto: u64,
}

impl RuleMasks {
    pub(crate) fn prove<const EXISTS: bool>(&self, index: &Index, view: &str) -> u64 {
        let mut masks = self.initial;
        let found = index.group_ids(view, EXISTS && self.no_veto != 0, |term| {
            let hit = self.patterns[term];
            masks[0] |= hit[0];
            masks[1] |= hit[1];
            masks[2] |= hit[2];
            masks[3] |= hit[3];
            if masks[3] == u64::MAX {
                return ControlFlow::Break(0);
            }
            // A veto-free rule is final as soon as its positive lanes agree.
            if EXISTS && self.no_veto != 0 {
                let proved = masks[0] & masks[1] & masks[2] & self.no_veto;
                if proved != 0 {
                    return ControlFlow::Break(proved);
                }
            }
            ControlFlow::Continue(())
        });
        observe!(
            MaskPositive,
            (masks[0] & masks[1] & masks[2]).count_ones() as usize
        );
        observe!(
            MaskVetoed,
            (masks[0] & masks[1] & masks[2] & masks[3]).count_ones() as usize
        );
        match found {
            ControlFlow::Break(proved) => proved,
            ControlFlow::Continue(()) => masks[0] & masks[1] & masks[2] & !masks[3],
        }
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        size_of::<Self>() + self.patterns.capacity() * size_of::<[u64; 4]>()
    }
}

impl Group {
    pub(super) fn rule_masks(&self) -> Option<RuleMasks> {
        let n = self.rules.len();
        debug_assert!(!self.segments.is_empty());
        if !(4..=64).contains(&n) {
            return None;
        }
        // Segments are contiguous by local rule, with positives before vetoes.
        // A segment's alternatives all receive the same mask lane.
        let mut lanes = Vec::with_capacity(self.segments.len());
        let mut initial = [0u64; 3];
        let mut veto = 0u64;
        for segments in self.segments.chunk_by(|a, b| a.local_rule == b.local_rule) {
            let bit = 1u64 << segments[0].local_rule.0;
            let mut positives = 0;
            for segment in segments {
                debug_assert!(segment.canonical_id.is_none());
                if segment.threshold != 1 {
                    return None;
                }
                if segment.negative {
                    veto |= bit;
                    lanes.push(3);
                } else {
                    if positives == 3 {
                        return None;
                    }
                    lanes.push(positives);
                    positives += 1;
                }
            }
            debug_assert!(positives > 0);
            for mask in &mut initial[positives..] {
                *mask |= bit;
            }
        }
        if veto == 0 {
            return None;
        }
        let mut patterns = Vec::with_capacity(self.dispatch.len());
        for postings in &self.dispatch {
            let mut masks = [0u64; 4];
            for posting in &self.subscribers[postings.clone()] {
                if posting.guard != UNCONDITIONAL {
                    return None;
                }
                let segment = &self.segments[posting.target];
                masks[lanes[posting.target]] |= 1u64 << segment.local_rule.0;
            }
            patterns.push(masks);
        }
        let valid = u64::MAX >> (64 - n);
        Some(RuleMasks {
            patterns,
            // Unused bits are already vetoed, so a full lane proves that
            // every valid rule has been vetoed, including at n < 64.
            initial: [initial[0], initial[1], initial[2], !valid],
            no_veto: valid & !veto,
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/masked.rs"]
mod tests;
