use std::ops::ControlFlow;

use super::{CompiledRule, CompiledSegment, Subscriber};
use crate::{search::Index, syntax::UNCONDITIONAL};

pub(crate) struct RuleMasks {
    // Indexed by pattern ID. The fourth lane contains all veto subscribers.
    patterns: Vec<[u64; 4]>,
    initial: [u64; 4],
    no_veto: u64,
    twice: u64,
}

pub(crate) struct TaggedMasks {
    pub(super) masks: RuleMasks,
    pub(super) raw: u64,
}

impl super::Group {
    pub(crate) fn tagged_ids(&self, text: &str) -> Option<u64> {
        self.tagged_proof(text, false)
    }

    pub(crate) fn tagged_proof(&self, text: &str, witness: bool) -> Option<u64> {
        let super::GroupPlan::Tagged(plan) = &self.plan else {
            return None;
        };
        if self.requires_non_ascii && text.is_ascii() {
            return Some(0);
        }
        let masks = &plan.masks;

        if !self.ascii_folded {
            // Stable labels admit only exact source symbols. An edit
            // affecting a spelling retries the ordinary joined scan.
            let labels = self
                .normalized
                .as_deref()
                .filter(|_| text.len() < crate::search::MIN_BLOCK_BYTES);
            if masks.twice != 0 {
                let mut proof = Proof::new(masks);
                let mut visit = |id: usize| {
                    let hit = masks.patterns[id];
                    proof.advance(hit, masks.twice, u64::MAX);
                    proof.merge(hit, u64::MAX)
                };
                if let Some(labels) = labels {
                    if let ControlFlow::Break(result) = labels.scan_until(
                        &self.index,
                        text,
                        |_| None,
                        |id, _| visit(id).map_break(|()| Some(0)),
                    ) {
                        return result;
                    }
                } else {
                    let bits = self.normalization_check.unwrap_or(self.pipeline.bits());
                    if crate::views::may_change(text, bits) {
                        return None;
                    }
                    // Buffered ID scans report each end exactly once across cuts.
                    let _ = self.index.group_ids(text, false, visit);
                }
                return Some(proof.proved());
            }
            if labels.is_some() {
                return masks.scan(&self.index, text, false, labels);
            }
            // A complete source scan can prove an exact rule even if an
            // edit could introduce a veto for a normalized rule.
            if witness && let Some(check) = self.normalization_check {
                let proved = masks.prove(&self.index, text, false);
                let raw = proved & plan.raw;
                if raw != 0 {
                    return Some(raw);
                }
                return (!crate::views::may_change(text, check)).then_some(proved);
            }
            // ASCII replacements only separate stable non-ASCII keys.
            let bits = self.normalization_check.unwrap_or(self.pipeline.bits());
            return (!crate::views::may_change(text, bits))
                .then(|| masks.prove(&self.index, text, false));
        }
        if !crate::views::only_ascii_case_changes(text) {
            return None;
        }
        let mut proof = Proof::new(masks);
        if masks.twice != 0 {
            let _ = self.independent_evidence(text, false, |pattern, span| {
                proof.folded::<true>(self, plan, text, pattern, span)
            });
            return Some(proof.proved());
        }
        let visit = |pattern, span| proof.folded::<false>(self, plan, text, pattern, span);
        // Folded masks merge by OR. Only the complete scope check can
        // retire a spelling, so overlaps and lane order are immaterial.
        let _ = if self.independent_starts(text).is_none()
            && let Some(blocks) = self.index.plain_blocks(text)
        {
            blocks.unordered_spans(visit)
        } else {
            self.independent_evidence(text, false, visit)
        };
        Some(proof.proved())
    }

    // Callers must establish source alignment before supplying hits.
    pub(crate) fn aligned_masks(&self) -> Option<AlignedMasks<'_>> {
        match &self.plan {
            super::GroupPlan::Tagged(plan) if self.ascii_folded => {
                Some(AlignedMasks::Folded(self, plan))
            }
            _ => self.local_masks().map(AlignedMasks::Local),
        }
    }
}

pub(crate) enum AlignedMasks<'a> {
    Local(&'a RuleMasks),
    Folded(&'a super::Group, &'a TaggedMasks),
}

#[derive(Clone, Copy)]
pub(crate) struct Proof {
    bits: [u64; 4],
    delivered: u64,
}

impl AlignedMasks<'_> {
    pub(crate) fn begin(&self) -> Proof {
        Proof::new(match self {
            Self::Local(masks) => masks,
            Self::Folded(_, plan) => &plan.masks,
        })
    }

    pub(crate) fn visit(
        &self,
        batch: &crate::search::BatchDfa<'_>,
        texts: &[&str],
        proofs: &mut [Proof],
    ) {
        use crate::search::BatchAction;
        let action = |result: ControlFlow<()>| {
            if result.is_break() {
                BatchAction::Retire
            } else {
                BatchAction::Continue
            }
        };
        // Choose once per tile. A counted pattern cannot retire after its first hit.
        if let Self::Folded(group, plan) = self
            && plan.masks.twice != 0
        {
            batch.visit(texts, |_, row, pattern, start, end| {
                action(proofs[row].folded::<true>(group, plan, texts[row], pattern, start..end))
            });
        } else {
            batch.visit(texts, |_, row, pattern, start, end| {
                action(self.record(&mut proofs[row], texts[row], pattern, start..end))
            });
        }
    }

    #[inline]
    fn record(
        &self,
        proof: &mut Proof,
        text: &str,
        pattern: usize,
        span: std::ops::Range<usize>,
    ) -> ControlFlow<()> {
        match self {
            Self::Local(masks) => {
                proof.merge(masks.patterns[pattern], u64::MAX)?;
                // With no veto subscribers the last proof settles the row.
                if masks.no_veto == !masks.initial[3] && proof.proved() == masks.no_veto {
                    return ControlFlow::Break(());
                }
                ControlFlow::Continue(())
            }
            Self::Folded(group, plan) => proof.folded::<false>(group, plan, text, pattern, span),
        }
    }
}

impl Proof {
    fn new(masks: &RuleMasks) -> Self {
        Self {
            bits: masks.initial,
            delivered: 0,
        }
    }

    // Both scanners call this once per reported spelling. Keep the
    // four accumulating words in the caller across consecutive hits.
    #[inline(always)]
    fn folded<const COUNT: bool>(
        &mut self,
        group: &super::Group,
        plan: &TaggedMasks,
        text: &str,
        pattern: usize,
        span: std::ops::Range<usize>,
    ) -> ControlFlow<()> {
        // Cache only complete deliveries. A folded-only match must
        // still admit a later exact occurrence of the same spelling.
        let bit = if pattern < 64 { 1u64 << pattern } else { 0 };
        if self.delivered & bit != 0 {
            return ControlFlow::Continue(());
        }
        let hit = plan.masks.patterns[pattern];
        // A later occurrence may still prove a raw condition.
        // Scope applies equally to positive and veto subscribers.
        let mut allow = u64::MAX;
        if (hit[0] | hit[1] | hit[2] | hit[3]) & plan.raw != 0 {
            let exact = match group.raw_words.get(pattern) {
                Some(Some(word)) => &text[span] == word.as_ref(),
                _ => !text.as_bytes()[span].iter().any(u8::is_ascii_uppercase),
            };
            if !exact {
                allow = !plan.raw;
            }
        }
        if COUNT {
            let complete = self.advance(hit, plan.masks.twice, allow);
            if allow == u64::MAX && complete {
                self.delivered |= bit;
            }
        } else if allow == u64::MAX {
            self.delivered |= bit;
        }
        self.merge(hit, allow)
    }

    // Before merging this occurrence, only rules that already had a first
    // hit can advance. A spelling can retire once all its counters are full.
    #[inline]
    fn advance(&mut self, hit: [u64; 4], twice: u64, allow: u64) -> bool {
        let first = twice & hit[0];
        self.bits[1] |= self.bits[0] & first & allow;
        first & !self.bits[0] == 0
    }

    #[inline]
    fn merge(&mut self, hit: [u64; 4], allow: u64) -> ControlFlow<()> {
        let bits = &mut self.bits;
        for i in 0..4 {
            bits[i] |= hit[i] & allow;
        }
        if bits[3] == u64::MAX {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }

    pub(crate) fn proved(self) -> u64 {
        let [a, b, c, veto] = self.bits;
        a & b & c & !veto
    }
}

impl RuleMasks {
    pub(super) fn reorder(&mut self, order: impl Iterator<Item = usize>) {
        self.patterns = order.map(|i| self.patterns[i]).collect();
    }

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
        if let Some(scalar) = normalized {
            if let ControlFlow::Break(result) =
                scalar.scan_until(index, view, |_| None, |id, _| visit(id).map_break(Some))
            {
                return result;
            }
        } else if let ControlFlow::Break(proved) = index.group_ids(view, early, visit) {
            return Some(proved);
        }
        Some(masks[0] & masks[1] & masks[2] & !masks[3])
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
        scoped: bool,
    ) -> Option<Self> {
        let n = rules.len();
        if n > u64::BITS as usize {
            return None;
        }
        // Reserve lanes 0 and 1 for two occurrences of one positive
        // term. Lane 2 remains available for an independent condition.
        let mut twice = 0;
        for segment in segments.iter().filter(|s| s.threshold != 1) {
            let bit = 1u64 << segment.local_rule.0;
            if !scoped || segment.negative || segment.threshold != 2 || twice & bit != 0 {
                return None;
            }
            twice |= bit;
        }
        let mut initial = [0u64; 3];
        let mut veto = 0u64;
        for (local, &global) in rules.iter().enumerate() {
            let rule = &metadata[global];
            let bit = 1u64 << local;
            if rule.has_negative {
                veto |= bit;
            }
            for lane in initial.get_mut(rule.positive + usize::from(twice & bit != 0)..)? {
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
                } else if twice & (1 << local) != 0 {
                    if segment.threshold == 2 { 0 } else { 2 }
                } else {
                    segment.edge - metadata[rules[local]].term_start
                };
                masks[lane] |= 1u64 << local;
            }
            patterns.push(masks);
        }
        let valid = u64::MAX >> (64 - n);
        Some(RuleMasks {
            twice,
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
