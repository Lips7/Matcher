use std::ops::ControlFlow;

use super::{CompiledRule, CompiledSegment, Subscriber};
use crate::{
    search::Index,
    syntax::{UNCONDITIONAL, boundary},
};

type EdgeMasks = [[u64; 4]; 4];

pub(crate) struct RuleMasks {
    // Each fact has a single spelling. Only fully unguarded plans
    // use spelling indices as fact IDs.
    pub(crate) direct_positions: bool,
    collect_heads: bool,
    // Indexed by pattern ID. The fourth lane contains all veto subscribers.
    patterns: Vec<[u64; 4]>,
    initial: [u64; 4],
    no_veto: u64,
    twice: u64,
    // Only guarded spellings need a separate row for each edge class.
    edges: Box<[Option<Box<EdgeMasks>>]>,
}

pub(crate) struct TaggedMasks {
    pub(super) masks: RuleMasks,
    pub(super) raw: u64,
}

impl super::Group {
    // A folded index already handles the remaining ASCII case changes.
    // Other indexes must lowercase the source before scanning it.
    #[inline]
    pub(crate) fn fold_preserves_spans(&self, text: &str) -> bool {
        if self.separators_inert && text.len() >= crate::search::MIN_EVIDENCE_BYTES {
            text.is_ascii() || !crate::views::may_change(text, crate::views::NON_SEPARATOR_FOLD)
        } else {
            crate::views::only_ascii_case_changes(text)
        }
    }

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
        if !masks.edges.is_empty() {
            return self.guarded_proof(plan, text);
        }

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
        if !self.fold_preserves_spans(text) {
            return None;
        }
        let mut proof = Proof::new(masks);
        if masks.twice != 0 {
            let _ = self.independent_evidence(text, false, |pattern, span| {
                proof.aligned::<true, false>(self, plan, text, pattern, span)
            });
            return Some(proof.proved());
        }
        let visit = |pattern, span| proof.aligned::<false, false>(self, plan, text, pattern, span);
        self.presence_spans(text, visit);
        Some(proof.proved())
    }

    fn presence_spans(
        &self,
        text: &str,
        visit: impl FnMut(usize, std::ops::Range<usize>) -> ControlFlow<()>,
    ) {
        // Folded masks merge by OR. Only the complete scope check can
        // retire a spelling, so overlaps and lane order are immaterial.
        let _ = if self.independent_starts(text).is_none()
            && let Some(blocks) = self.index.plain_blocks(text)
        {
            blocks.unordered_spans(visit)
        } else {
            self.independent_evidence(text, false, visit)
        };
    }

    #[inline]
    fn exact_spelling(&self, text: &str, pattern: usize, span: std::ops::Range<usize>) -> bool {
        match self.raw_words.get(pattern) {
            Some(Some(word)) => &text[span] == word.as_ref(),
            _ => !text.as_bytes()[span].iter().any(u8::is_ascii_uppercase),
        }
    }

    #[inline(never)]
    fn guarded_proof(&self, plan: &TaggedMasks, text: &str) -> Option<u64> {
        let masks = &plan.masks;
        let mut proof = Proof::new(masks);
        if !self.ascii_folded {
            // Stable labels preserve every participating scalar. A neighbor
            // outside the dictionary may still change its word class.
            debug_assert!(self.raw_words.is_empty());
            let labels = self
                .normalized
                .as_deref()
                .filter(|_| text.len() < crate::search::MIN_BLOCK_BYTES)?;
            if let ControlFlow::Break(result) = labels.scan_until(
                &self.index,
                text,
                |_| None,
                |pattern, span| {
                    let hit = if let Some(edges) = &masks.edges[pattern] {
                        let raw = boundary::class(text, &span).trailing_zeros() as usize;
                        let norm =
                            boundary::normalized_class(text, &span).trailing_zeros() as usize;
                        std::array::from_fn(|i| {
                            (edges[raw][i] & plan.raw) | (edges[norm][i] & !plan.raw)
                        })
                    } else {
                        masks.patterns[pattern]
                    };
                    proof.advance(hit, masks.twice, u64::MAX);
                    proof.merge(hit, u64::MAX).map_break(|()| Some(0))
                },
            ) {
                return result;
            }
            return Some(proof.proved());
        }
        if !crate::views::only_ascii_case_changes(text) {
            return None;
        }
        let _ = self.independent_evidence(text, false, |pattern, span| {
            proof.aligned::<true, true>(self, plan, text, pattern, span)
        });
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

    pub(crate) fn visit<const N: usize>(
        &self,
        batch: &crate::search::BatchDfa<'_>,
        texts: &[&str],
        proofs: &mut [Proof; N],
    ) {
        use crate::search::BatchAction;
        if let Self::Local(masks) = self
            && masks.collect_heads
        {
            return batch.visit_heads::<N>(texts, |row, id| {
                let _ = proofs[row].merge(masks.patterns[id], u64::MAX);
            });
        }
        let action = |result: ControlFlow<()>| {
            if result.is_break() {
                BatchAction::Retire
            } else {
                BatchAction::Continue
            }
        };
        // Choose once per tile. A counted pattern cannot retire after its first hit.
        if let Self::Folded(group, plan) = self
            && !plan.masks.edges.is_empty()
        {
            batch.visit(texts, |_, row, pattern, start, end| {
                action(proofs[row].aligned::<true, true>(
                    group,
                    plan,
                    texts[row],
                    pattern,
                    start..end,
                ))
            });
        } else if let Self::Folded(group, plan) = self
            && plan.masks.twice != 0
        {
            batch.visit(texts, |_, row, pattern, start, end| {
                action(proofs[row].aligned::<true, false>(
                    group,
                    plan,
                    texts[row],
                    pattern,
                    start..end,
                ))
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
            Self::Folded(group, plan) => {
                proof.aligned::<false, false>(group, plan, text, pattern, span)
            }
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
    fn aligned<const COUNT: bool, const GUARDED: bool>(
        &mut self,
        group: &super::Group,
        plan: &TaggedMasks,
        text: &str,
        pattern: usize,
        span: std::ops::Range<usize>,
    ) -> ControlFlow<()> {
        // Cache only complete deliveries. A folded-only match must
        // still admit a later exact occurrence of the same spelling.
        let mut bit = if pattern < 64 { 1u64 << pattern } else { 0 };
        if self.delivered & bit != 0 {
            return ControlFlow::Continue(());
        }
        let hit = if GUARDED && let Some(edges) = &plan.masks.edges[pattern] {
            // A later occurrence can satisfy a different edge class.
            bit = 0;
            edges[boundary::class(text, &span).trailing_zeros() as usize]
        } else {
            plan.masks.patterns[pattern]
        };
        // A later occurrence may still prove a raw condition.
        // Scope applies equally to positive and veto subscribers.
        let mut allow = u64::MAX;
        if (hit[0] | hit[1] | hit[2] | hit[3]) & plan.raw != 0
            && !group.exact_spelling(text, pattern, span)
        {
            allow = !plan.raw;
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
    pub(crate) fn positions(
        &self,
        group: &super::Group,
        text: &str,
        spans: &mut [(u16, u16); 64],
    ) -> Option<u64> {
        let labels = if group.pipeline == crate::Transform::NONE
            || (group.ascii_folded && group.fold_preserves_spans(text))
        {
            None
        } else {
            Some(group.normalized_index(text)?)
        };
        if !self.edges.is_empty() {
            return self.guarded_view::<false>(group, text, labels, |p, class, span| {
                for target in &*group.targets[p] {
                    if target.guard & class != 0 {
                        let slot = &mut spans[target.fact];
                        if slot.1 == 0 || span.start < usize::from(slot.0) {
                            *slot = (span.start as u16, span.end as u16);
                        }
                    }
                }
            });
        }
        let mut proof = Proof::new(self);
        let mut remaining = self.patterns.len();
        let visit = |p: usize, span: std::ops::Range<usize>| {
            let bit = 1u64 << p;
            if proof.delivered & bit != 0 {
                return ControlFlow::Continue(());
            }
            proof.delivered |= bit;
            spans[p] = (span.start as u16, span.end as u16);
            proof.merge(self.patterns[p], u64::MAX)?;
            remaining -= 1;
            if remaining == 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        if let Some(labels) = labels {
            // A width-changing edit can add a hit or a veto. No partial
            // proof escapes when we retry with a projected view.
            if matches!(
                labels.scan(&group.index, text, visit),
                ControlFlow::Continue(Some(_))
            ) {
                return None;
            }
        } else {
            let _ = group.independent_evidence(text, self.no_veto != 0, visit);
        }
        Some(proof.proved())
    }

    #[inline]
    pub(crate) fn scan_view(
        &self,
        group: &super::Group,
        view: &str,
        witness: bool,
        labels: Option<&crate::search::Normalized>,
    ) -> Option<u64> {
        if self.edges.is_empty() {
            return self.scan(&group.index, view, witness, labels);
        }
        if witness && self.no_veto != 0 {
            self.guarded_view::<true>(group, view, labels, |_, _, _| {})
        } else {
            self.guarded_view::<false>(group, view, labels, |_, _, _| {})
        }
    }

    fn guarded_view<const EARLY: bool>(
        &self,
        group: &super::Group,
        view: &str,
        labels: Option<&crate::search::Normalized>,
        mut record: impl FnMut(usize, u8, &std::ops::Range<usize>),
    ) -> Option<u64> {
        let mut proof = Proof::new(self);
        // Repeated spellings can have different neighbors on every hit.
        let mut visit = |p: usize, span, normalized| {
            let hit = match &self.edges[p] {
                Some(edges) => {
                    let class = if normalized {
                        boundary::normalized_class(view, &span)
                    } else {
                        boundary::class(view, &span)
                    };
                    record(p, class, &span);
                    edges[class.trailing_zeros() as usize]
                }
                None => {
                    record(p, UNCONDITIONAL, &span);
                    self.patterns[p]
                }
            };
            proof.merge(hit, u64::MAX).map_break(|()| 0)?;
            if EARLY {
                // A later veto can still invalidate the other IDs.
                let ready = proof.proved() & self.no_veto;
                if ready != 0 {
                    return ControlFlow::Break(ready);
                }
            }
            ControlFlow::Continue(())
        };
        let result = if let Some(labels) = labels {
            // A participating edit may add a hit or veto. Discard this
            // partial proof and retry on the fully normalized text.
            labels.scan_until(
                &group.index,
                view,
                |_| None,
                |p, span| visit(p, span, true).map_break(Some),
            )
        } else {
            group
                .independent_evidence(view, EARLY, |p, span| visit(p, span, false))
                .map_break(Some)
        };
        result.break_value().unwrap_or_else(|| Some(proof.proved()))
    }

    pub(super) fn reorder(&mut self, order: impl Iterator<Item = usize> + Clone) {
        if !self.edges.is_empty() {
            self.edges = order.clone().map(|i| self.edges[i].take()).collect();
        }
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
        debug_assert!(self.edges.is_empty());
        let mut masks = self.initial;
        // A witness needs one final rule. To finish a full query early,
        // every rule must be proved or every rule vetoed.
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
        } else {
            // An all-veto result can also settle early. Keep dense candidate
            // sampling for filtered DFAs, which cannot deliver from four lanes.
            let veto = self.no_veto == 0 && index.unfiltered_dfa().is_some();
            if let ControlFlow::Break(proved) = index.presence(view, early || veto, visit) {
                return Some(proved);
            }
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
        let valid = u64::MAX >> (64 - n);
        // Bound standalone boundary tables just like counted projections.
        let guarded_view =
            !direct && n == metadata.len() && distinct <= super::input::MAX_TABLE_POSTINGS;
        let mut patterns = Vec::with_capacity(distinct);
        let mut edges = Vec::new();
        for row in postings.chunk_by(|a, b| a.0 == b.0) {
            let guarded = row.iter().any(|(_, sub)| sub.guard() != UNCONDITIONAL);
            if guarded && !scoped && !guarded_view {
                return None;
            }
            let mut classes = guarded.then(|| Box::new([[0; 4]; 4]));
            let mut masks = [0u64; 4];
            for &(_, posting) in row {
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
                if let Some(classes) = &mut classes {
                    for (index, class) in classes.iter_mut().enumerate() {
                        if posting.guard() & (1 << index) != 0 {
                            class[lane] |= 1u64 << local;
                        }
                    }
                }
            }
            if classes.is_some() {
                edges.resize_with(distinct, || None);
                edges[patterns.len()] = classes;
            }
            patterns.push(masks);
        }
        Some(RuleMasks {
            direct_positions: false,
            // Keep immediate delivery when a single spelling can veto every rule.
            collect_heads: twice == 0
                && edges.is_empty()
                && patterns.len() <= u64::BITS as usize
                && !patterns.iter().any(|hit| hit[3] == valid),
            twice,
            edges: edges.into_boxed_slice(),
            patterns,
            // Unused bits are already vetoed, so a full lane proves that
            // every valid rule has been vetoed, including at n < 64.
            initial: [initial[0], initial[1], initial[2], !valid],
            no_veto: valid & !veto,
        })
    }
}

// Eight packed blocks fit in one 64-byte row. Each spelling can update
// the complete proof without following a chain for each of its facts.
type Row = [u64; 8];

pub(crate) struct DenseBlocks {
    initial: Row,
    transformed: Row,
    patterns: Vec<Row>,
    counts: Option<Box<Thresholds>>,
}

#[derive(Default)]
struct Thresholds {
    by_pattern: Vec<u64>,
    // Only single-view plans can classify neighbors on the prepared text.
    // Each spelling starts a run of either one or four contribution rows.
    classes: Vec<(usize, bool)>,
    raw: u64,
    // A fact can appear under several spellings and serve either polarity.
    steps: Vec<(u32, Row)>,
}

impl Thresholds {
    #[inline]
    fn advance(
        &self,
        proof: &mut Row,
        counts: &mut [u32; 64],
        live: &mut u64,
        pattern: usize,
        exact: bool,
    ) -> bool {
        let mut pending =
            self.by_pattern[pattern] & *live & if exact { u64::MAX } else { !self.raw };
        while pending != 0 {
            let id = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            let (limit, row) = &self.steps[id];
            counts[id] += 1;
            if counts[id] == *limit {
                *live &= !(1 << id);
                for (word, bits) in proof.iter_mut().zip(row) {
                    *word |= *bits;
                }
            }
        }
        self.by_pattern[pattern] & *live == 0
    }
}

impl DenseBlocks {
    pub(super) fn build(
        group: &super::Group,
        rules: &[CompiledRule],
        hits: &[super::facts::BlockHit],
        initial: &[u64],
    ) -> Option<Box<Self>> {
        if (rules.len() <= 64 && group.uncounted)
            || matches!(group.plan, super::GroupPlan::Tagged(_))
            || initial.len() > 8
            || (group.pipeline != crate::Transform::NORMALIZE && !group.pipeline.is_empty())
            || (!group.ascii_folded && !group.raw_words.is_empty())
        {
            return None;
        }
        let mut rows = group.targets.len();
        let mut counts = (!group.uncounted).then(Box::<Thresholds>::default);
        if !group.unguarded {
            let table = counts.as_mut()?;
            table.classes.reserve_exact(rows);
            rows = 0;
            for targets in &group.targets {
                let guarded = targets.iter().any(|t| t.guard != UNCONDITIONAL);
                table.classes.push((rows, guarded));
                rows += if guarded { 4 } else { 1 };
                if rows > super::input::MAX_TABLE_POSTINGS {
                    return None;
                }
            }
        }
        if let Some(table) = &mut counts {
            table.by_pattern.reserve_exact(rows);
        }
        let mut plan = Box::new(Self {
            initial: [0; 8],
            transformed: [0; 8],
            patterns: Vec::with_capacity(rows),
            counts,
        });
        plan.initial[..initial.len()].copy_from_slice(initial);
        for (id, rule) in rules.iter().enumerate() {
            if rule.transform == crate::Transform::NORMALIZE {
                plan.transformed[id / 16] |= 15 << (4 * (id % 16));
            }
        }
        let mut ids = std::collections::BTreeMap::new();
        for (p, targets) in group.targets.iter().enumerate() {
            let guarded = !group.unguarded && plan.counts.as_ref()?.classes[p].1;
            for index in 0..if guarded { 4 } else { 1 } {
                let class = 1 << index;
                let mut direct = [0; 8];
                let mut pending = 0;
                for target in targets.iter() {
                    if target.guard & class == 0 {
                        continue;
                    }
                    let row = if target.threshold == 1 {
                        &mut direct
                    } else {
                        let counts = plan.counts.as_mut()?;
                        let id = *ids.entry(target.fact).or_insert_with(|| {
                            counts.steps.push((target.threshold, [0; 8]));
                            counts.steps.len() - 1
                        });
                        if id >= 64 {
                            return None;
                        }
                        pending |= 1u64 << id;
                        if target.scope == super::Scope::Raw {
                            counts.raw |= 1u64 << id;
                        }
                        &mut counts.steps[id].1
                    };
                    let mut hit = hits[target.fact];
                    loop {
                        row[hit.word] |= hit.bits;
                        if hit.next == usize::MAX {
                            break;
                        }
                        hit = hits[hit.next];
                    }
                }
                plan.patterns.push(direct);
                if let Some(counts) = &mut plan.counts {
                    counts.by_pattern.push(pending);
                }
            }
        }
        Some(plan)
    }

    pub(crate) fn row(
        &self,
        group: &super::Group,
        text: &str,
        row: crate::search::RowEvidence<'_>,
    ) -> Row {
        let mut proof = self.initial;
        if let Some(plan) = &self.counts {
            let _ = row.visit(self.counted(plan, group, text, &mut proof));
        } else {
            let _ = row.visit(|p, span| {
                self.record(group, &mut proof, text, p, span);
                ControlFlow::<()>::Continue(())
            });
        }
        proof
    }

    // Count each occurrence once, including suffixes. Only retire a
    // spelling when both scopes and all of its thresholds are settled.
    fn counted(
        &self,
        plan: &Thresholds,
        group: &super::Group,
        text: &str,
        proof: &mut Row,
    ) -> impl FnMut(usize, std::ops::Range<usize>) -> ControlFlow<()> {
        let mut counts = [0; 64];
        let mut live = u64::MAX;
        let mut seen = [0u64; 8];
        move |p, span| {
            let bit = 1u64 << (p % 64);
            let slot = seen.get_mut(p / 64);
            if !matches!(slot, Some(ref word) if **word & bit != 0) {
                let exact = self.record(group, proof, text, p, span);
                if plan.advance(proof, &mut counts, &mut live, p, exact)
                    && exact
                    && let Some(word) = slot
                {
                    *word |= bit;
                }
            }
            ControlFlow::Continue(())
        }
    }

    #[inline]
    fn record(
        &self,
        group: &super::Group,
        proof: &mut Row,
        text: &str,
        pattern: usize,
        span: std::ops::Range<usize>,
    ) -> bool {
        let exact = group.exact_spelling(text, pattern, span);
        let hit = &self.patterns[pattern];
        for i in 0..8 {
            proof[i] |= hit[i] & if exact { u64::MAX } else { self.transformed[i] };
        }
        exact
    }

    pub(crate) fn scan(&self, group: &super::Group, text: &str) -> Option<Row> {
        if group.requires_non_ascii && text.is_ascii() {
            return Some(self.initial);
        }
        let mut proof = self.initial;
        if group.ascii_folded {
            if !group.fold_preserves_spans(text) {
                return None;
            }
            if let Some(plan) = &self.counts {
                let _ = group.independent_evidence(
                    text,
                    false,
                    self.counted(plan, group, text, &mut proof),
                );
                return Some(proof);
            }
            // Cache complete deliveries only. Further ordinals are safe
            // to replay because these rows have no counted subscribers.
            let mut seen = [0u64; 8];
            group.presence_spans(text, |pattern, span| {
                let bit = 1u64 << (pattern % 64);
                let slot = seen.get_mut(pattern / 64);
                if !matches!(slot, Some(ref word) if **word & bit != 0)
                    && self.record(group, &mut proof, text, pattern, span)
                    && let Some(word) = slot
                {
                    *word |= bit;
                }
                ControlFlow::Continue(())
            });
        } else if let Some(plan) = &self.counts {
            Self::scan_exact(
                group,
                text,
                self.counted_ids::<false>(plan, &mut proof, &mut [0; 64]),
            )?;
        } else {
            Self::scan_exact(group, text, |p| {
                self.deliver(&mut proof, p);
                ControlFlow::Continue(())
            })?;
        }
        Some(proof)
    }

    fn deliver(&self, proof: &mut Row, p: usize) {
        for (slot, hit) in proof.iter_mut().zip(self.patterns[p]) {
            *slot |= hit;
        }
    }

    fn counted_ids<const RETIRE: bool>(
        &self,
        plan: &Thresholds,
        proof: &mut Row,
        counts: &mut [u32; 64],
    ) -> impl FnMut(usize) -> ControlFlow<()> {
        let mut live = u64::MAX;
        // Track one word of settled spellings on full blocks. Higher
        // ordinals can replay: the live mask already excludes reached
        // thresholds and presence bits are idempotent.
        let mut seen = 0u64;
        move |p| {
            let bit = if RETIRE && p < 64 { 1u64 << p } else { 0 };
            if seen & bit == 0 {
                self.deliver(proof, p);
                if plan.advance(proof, counts, &mut live, p, true) {
                    seen |= bit;
                }
            }
            ControlFlow::Continue(())
        }
    }

    // Select a row once per occurrence. A fact subscribed through two
    // matching alternatives still has only one bit in the selected row.
    fn classified<const RETIRE: bool, const NORMALIZED: bool>(
        &self,
        plan: &Thresholds,
        text: &str,
        proof: &mut Row,
        counts: &mut [u32; 64],
    ) -> impl FnMut(usize, std::ops::Range<usize>) -> ControlFlow<()> {
        let mut hit = self.counted_ids::<RETIRE>(plan, proof, counts);
        move |p, span| {
            let (first, guarded) = plan.classes[p];
            let offset = if guarded {
                if NORMALIZED {
                    boundary::normalized_class(text, &span)
                } else {
                    boundary::class(text, &span)
                }
                .trailing_zeros() as usize
            } else {
                0
            };
            hit(first + offset)
        }
    }

    // Batch eligibility guarantees that the DFA saw this view directly.
    pub(crate) fn projected_row(&self, text: &str, row: crate::search::RowEvidence<'_>) -> Row {
        let mut proof = self.initial;
        let plan = self.counts.as_deref().expect("counted input plan");
        let mut counts = [0; 64];
        if !plan.classes.is_empty() {
            let _ = row.visit(self.classified::<false, false>(plan, text, &mut proof, &mut counts));
        } else {
            let mut hit = self.counted_ids::<false>(plan, &mut proof, &mut counts);
            let _ = row.visit(|p, _| hit(p));
        }
        proof
    }

    // The single input view already encodes the entire rule scope.
    pub(crate) fn projected(
        &self,
        group: &super::Group,
        text: &str,
        buffer: &mut crate::views::TextBuffer,
    ) -> Row {
        if group.pipeline.is_empty() {
            return self.projected_view(group, text);
        }
        // A width-changing substitution can interrupt this scan. Keep its
        // counters local so the projected retry starts with no evidence.
        if let Some(index) = group.normalized_index(text) {
            let mut proof = self.initial;
            let plan = self.counts.as_deref().expect("counted input plan");
            let mut counts = [0; 64];
            let complete = if plan.classes.is_empty() {
                let mut visit = self.counted_ids::<false>(plan, &mut proof, &mut counts);
                index.scan(&group.index, text, |p, _| visit(p))
            } else {
                index.scan(
                    &group.index,
                    text,
                    self.classified::<false, true>(plan, text, &mut proof, &mut counts),
                )
            };
            if matches!(complete, ControlFlow::Continue(None)) {
                return proof;
            }
        }
        let view = group.search_pipeline(text).apply_with(text, buffer);
        let proof = self.projected_view(group, &view);
        buffer.recycle(view);
        proof
    }

    fn projected_view(&self, group: &super::Group, view: &str) -> Row {
        if view.len() >= crate::search::MIN_BLOCK_BYTES {
            self.projected_scan::<true>(group, view)
        } else {
            self.projected_scan::<false>(group, view)
        }
    }

    fn projected_scan<const RETIRE: bool>(&self, group: &super::Group, view: &str) -> Row {
        let mut proof = self.initial;
        let plan = self.counts.as_deref().expect("counted input plan");
        let mut counts = [0; 64];
        if plan.classes.is_empty() {
            let _ = group.index.group_ids(
                view,
                false,
                self.counted_ids::<RETIRE>(plan, &mut proof, &mut counts),
            );
        } else {
            // Only a single class row can retire. The same spelling with
            // different neighbors may still contribute to other counters.
            let _ = group.independent_evidence(
                view,
                false,
                self.classified::<RETIRE, false>(plan, view, &mut proof, &mut counts),
            );
        }
        proof
    }

    fn scan_exact(
        group: &super::Group,
        text: &str,
        mut visit: impl FnMut(usize) -> ControlFlow<()>,
    ) -> Option<()> {
        if text.len() < crate::search::MIN_BLOCK_BYTES
            && let Some(labels) = group.normalized.as_deref()
        {
            if let ControlFlow::Continue(Some(_)) = labels.scan(&group.index, text, |p, _| visit(p))
            {
                return None;
            }
        } else {
            if crate::views::may_change(
                text,
                group.normalization_check.unwrap_or(group.pipeline.bits()),
            ) {
                return None;
            }
            let _ = group.index.group_ids(text, false, visit);
        }
        Some(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/masked.rs"]
mod tests;
