use std::ops::ControlFlow;

use super::{CompiledRule, CompiledSegment, Subscriber};
use crate::{search::Index, syntax::UNCONDITIONAL};

pub(crate) struct RuleMasks {
    // Indexed by pattern ID. The fourth lane contains all veto subscribers.
    patterns: Vec<[u64; 4]>,
    initial: [u64; 4],
    no_veto: u64,
}

impl RuleMasks {
    #[inline]
    pub(crate) fn prove(&self, index: &Index, view: &str, witness: bool) -> u64 {
        self.scan(index, view, witness, None)
            .expect("ordinary view")
    }

    #[inline]
    pub(crate) fn scan(
        &self,
        index: &Index,
        view: &str,
        witness: bool,
        normalized: Option<&crate::search::Normalized>,
    ) -> Option<u64> {
        let mut masks = self.initial;
        // A witness needs one final rule. To finish a full query early,
        // every rule must be final, which is possible here without vetoes.
        let early = self.no_veto != 0 && (witness || self.no_veto == !masks[3]);
        let mut visit = |term: usize| {
            let hit = self.patterns[term];
            masks[0] |= hit[0];
            masks[1] |= hit[1];
            masks[2] |= hit[2];
            masks[3] |= hit[3];
            if masks[3] == u64::MAX {
                return ControlFlow::Break(0);
            }
            if early {
                let proved = masks[0] & masks[1] & masks[2] & self.no_veto;
                if proved != 0 && (witness || proved == self.no_veto) {
                    return ControlFlow::Break(proved);
                }
            }
            ControlFlow::Continue(())
        };
        let found = if let Some(scalar) = normalized {
            match scalar.scan(index, view, |id, _| visit(id)) {
                ControlFlow::Break(bits) => return Some(bits),
                ControlFlow::Continue(Some(_)) => return None,
                ControlFlow::Continue(None) => ControlFlow::Continue(()),
            }
        } else {
            index.group_ids(view, early, visit)
        };
        Some(match found {
            ControlFlow::Break(proved) => proved,
            ControlFlow::Continue(()) => masks[0] & masks[1] & masks[2] & !masks[3],
        })
    }

    // All indexed words survive the transform. A complete raw scan
    // can already prove conjunctions, but new words may still supply
    // a veto. A borrowed view settles even those rules and misses.
    pub(crate) fn stable_witness(
        &self,
        group: &super::Group,
        text: &str,
        buffer: &mut crate::views::TextBuffer,
    ) -> u64 {
        debug_assert!(group.stable_terms);
        let raw = self.prove(&group.index, text, true);
        if raw & self.no_veto != 0 {
            return raw & self.no_veto;
        }
        let view = group.search_pipeline(text).apply_with(text, buffer);
        if matches!(view, std::borrow::Cow::Borrowed(_)) {
            return raw;
        }
        let proved = self.prove(&group.index, &view, true);
        buffer.recycle(view);
        proved
    }

    pub(super) fn build(
        rules: &[usize],
        metadata: &[CompiledRule],
        segments: &[CompiledSegment],
        postings: &[(&str, Subscriber)],
        distinct: usize,
        direct: bool,
    ) -> Option<Self> {
        let n = rules.len();
        if n > u64::BITS as usize || segments.iter().any(|s| s.threshold != 1) {
            return None;
        }
        let mut initial = [0u64; 3];
        let mut veto = 0u64;
        for (local, &global) in rules.iter().enumerate() {
            let rule = &metadata[global];
            let bit = 1u64 << local;
            if rule.has_negative {
                veto |= bit;
            }
            for lane in initial.get_mut(rule.positive..)? {
                *lane |= bit;
            }
        }
        if veto == 0 && !direct {
            return None;
        }
        let mut patterns = Vec::with_capacity(distinct);
        for row in postings.chunk_by(|a, b| a.0 == b.0) {
            let mut masks = [0u64; 4];
            for &(_, posting) in row {
                if posting.guard() != UNCONDITIONAL {
                    return None;
                }
                let segment = &segments[posting.target()];
                let local = segment.local_rule.0;
                // Positive terms use their canonical offset in the rule.
                // All vetoes share the last lane, even after fact merging.
                let lane = if segment.negative {
                    3
                } else {
                    segment.edge - metadata[rules[local]].term_start
                };
                masks[lane] |= 1u64 << local;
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
