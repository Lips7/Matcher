mod literals;
mod position;
mod scratch;
mod seen;
mod slots;

use std::ops::ControlFlow;

use position::{raw_threshold, raw_threshold_range};
use scratch::Count;
pub(crate) use scratch::Scratch;
pub(crate) use seen::{Bitmap, LiteralBits, Seen};

use crate::{RuleId, compiler::Compiled, syntax::boundary::BOTH_EDGES};

fn contains_veto(text: &str, needle: &str) -> bool {
    memchr::memchr(needle.as_bytes()[0], text.as_bytes()).is_some_and(|start| {
        memchr::memmem::find(&text.as_bytes()[start..], needle.as_bytes()).is_some()
    })
}

impl Compiled {
    fn matches<'a, 's>(&'a self, scratch: &'s Scratch) -> impl Iterator<Item = RuleId> + 's
    where
        'a: 's,
    {
        let rules = self.general_rules();
        scratch
            .candidates
            .iter()
            .copied()
            .filter(|&idx| self.final_candidates() || !scratch.is_vetoed(idx.0))
            .map(|idx| rules[idx.0].id())
    }

    pub(crate) fn any(&self, text: &str, scratch: &mut Scratch) -> Option<RuleId> {
        let rules = self.general_rules();
        if let Some(group) = self.direct_majority_identity(text) {
            let pattern = group.index.first_pattern(text)?;
            if let Some(id) = group.direct_hit(pattern) {
                return Some(rules[id.0].id());
            }
        }
        if let ControlFlow::Break(witness) = self.search::<true>(text, scratch) {
            return Some(rules[witness].id());
        }
        scratch
            .candidates
            .iter()
            .copied()
            .find(|&idx| !scratch.is_vetoed(idx.0))
            .map(|idx| rules[idx.0].id())
    }

    pub(crate) fn all(&self, text: &str, scratch: &mut Scratch, output: &mut Vec<RuleId>) {
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && let Some(threshold) = raw_threshold(group)
        {
            if raw_threshold_range(group, text, threshold).is_some() {
                output.push(rules[group.rules[0].0].id());
            }
            return;
        }
        if let [group] = self.groups.as_slice()
            && let Some(guards) = group.guarded_single_literal()
        {
            let view = group.pipeline.apply(text);
            let classes = group.observed_guard_classes(&view);
            if classes & BOTH_EDGES != 0 {
                output.extend(group.rules.iter().map(|&rule| rules[rule.0].id()));
                return;
            }
            if classes == 0 {
                return;
            }
            output.extend(
                group
                    .rules
                    .iter()
                    .zip(guards)
                    .filter(|(_, guard)| *guard & classes != 0)
                    .map(|(&rule, _)| rules[rule.0].id()),
            );
            return;
        }
        // Block scans report unordered pattern IDs. Keep tentative results
        // private until every hit is direct. A fallback starts a fresh epoch.
        if text.len() >= crate::search::MIN_BLOCK_BYTES
            && let Some(group) = self.direct_majority_identity(text)
            && let Some(blocks) = group.index.plain_blocks(text)
        {
            scratch.start(rules.len());
            if group.visit_direct_ids(blocks, |id| scratch.proof(id)) {
                output.extend(self.matches(scratch));
                return;
            }
        }
        let _ = self.search::<false>(text, scratch);
        output.extend(self.matches(scratch));
    }

    fn search<const EXISTS: bool>(&self, text: &str, scratch: &mut Scratch) -> ControlFlow<usize> {
        if let Some(plan) = self.rule_masks() {
            observe!(MaskQueries);
            // The masks already resolve every veto. No result slots or
            // per-view counters are needed, even for exhaustive queries.
            scratch.candidates.clear();
            return self.search_masked::<EXISTS>(text, scratch, &self.groups[0], plan);
        }
        if let Some(plan) = self.anchor_plan() {
            observe!(AnchorQueries);
            // Every nomination is fully verified before it becomes a result.
            scratch.candidates.clear();
            scratch.anchors.clear();
            for (group, plan) in self.groups.iter().zip(plan) {
                self.search_anchors::<EXISTS>(text, scratch, group, plan)?;
            }
            return ControlFlow::Continue(());
        }
        scratch.start(if !EXISTS && self.direct_proofs() {
            0
        } else {
            self.rule_count()
        });
        if let Some(veto) = self.deferred_veto(text) {
            observe!(DeferredVetoQueries);
            // The direct evaluator stops on the sole positive proof. Check
            // the whole document before allowing that candidate to escape.
            let proof =
                self.search_views::<false, false, false, true>(text, scratch, &mut Vec::new());
            if proof.is_break() && contains_veto(text, veto) {
                scratch.candidates.clear();
                return ControlFlow::Continue(());
            }
            return proof;
        }
        const MIN_FACT_INPUT: usize = 64;
        if !self.has_shared_facts || text.len() < MIN_FACT_INPUT {
            return self.search_inner::<EXISTS, false>(text, scratch, &mut Vec::new());
        }
        let mut facts = std::mem::take(&mut scratch.facts);
        let result = self.search_inner::<EXISTS, true>(text, scratch, &mut facts);
        scratch.facts = facts;
        result
    }

    fn search_masked<const EXISTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        group: &crate::compiler::Group,
        plan: &crate::compiler::RuleMasks,
    ) -> ControlFlow<usize> {
        let view = group
            .search_pipeline(text)
            .apply_with(text, &mut scratch.projection.text);
        let mut proved = plan.prove::<EXISTS>(&group.index, &view);
        scratch.projection.text.recycle(view);
        if EXISTS && proved != 0 {
            return ControlFlow::Break(group.rules[proved.trailing_zeros() as usize].0);
        }
        while proved != 0 {
            scratch
                .candidates
                .push(group.rules[proved.trailing_zeros() as usize]);
            proved &= proved - 1;
        }
        ControlFlow::Continue(())
    }

    fn search_anchors<const EXISTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        group: &crate::compiler::Group,
        plan: &crate::compiler::AnchorPlan,
    ) -> ControlFlow<usize> {
        scratch.view(group);
        let epoch = scratch.view_epoch;
        let view = group
            .search_pipeline(text)
            .apply_with(text, &mut scratch.projection.text);
        let scan = |term: usize| {
            // All subscribers of a term require the same count.
            if scratch.segments[term].increment_until(epoch, plan.thresholds[term]) {
                let nominated = plan.anchored(term);
                if nominated.is_empty() {
                    return ControlFlow::Continue(());
                }
                // A lone positive term has no pending veto or other condition.
                if EXISTS && plan.rule_terms(nominated[0]).len() == 1 {
                    return ControlFlow::Break(group.rule_index(nominated[0]).0);
                }
                scratch.anchors.extend_from_slice(nominated);
            }
            ControlFlow::Continue(())
        };
        let found = group
            .index
            .group_ids(&view, EXISTS && plan.early_witness, scan);
        scratch.projection.text.recycle(view);
        found?;
        let seen = &scratch.segments;
        let rules = self.general_rules();
        observe!(AnchorNominations, scratch.anchors.len());
        for local in scratch.anchors.drain(..) {
            observe!(AnchorChecks);
            let global = group.rule_index(local);
            let (positive, veto) = plan.rule_terms(local).split_at(rules[global.0].positive);
            let satisfied = |&t: &usize| seen[t].reached(epoch, plan.thresholds[t]);
            if !positive[1..].iter().all(satisfied) {
                continue;
            }
            if veto.iter().any(satisfied) {
                observe!(AnchorVetoes);
                continue;
            }
            observe!(AnchorAccepted);
            if EXISTS {
                return ControlFlow::Break(global.0);
            }
            scratch.candidates.push(global);
        }
        ControlFlow::Continue(())
    }

    fn search_inner<const EXISTS: bool, const FACTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        facts: &mut Vec<Count>,
    ) -> ControlFlow<usize> {
        if !EXISTS && self.direct_proofs() {
            // One view and no vetoes: each completed rule can be recorded once.
            self.search_views::<false, FACTS, false, true>(text, scratch, facts)
        } else if self.shared_prefixes.is_empty() {
            self.search_views::<EXISTS, FACTS, false, false>(text, scratch, facts)
        } else {
            self.search_views::<EXISTS, FACTS, true, false>(text, scratch, facts)
        }
    }

    fn search_views<
        const EXISTS: bool,
        const FACTS: bool,
        const SHARED: bool,
        const DIRECT: bool,
    >(
        &self,
        text: &str,
        scratch: &mut Scratch,
        facts: &mut Vec<Count>,
    ) -> ControlFlow<usize> {
        let rules = self.general_rules();
        let mut shared = SHARED.then(|| crate::views::SharedViews::new(text, self.shared_prefixes));
        let mask = shared.as_ref().map(crate::views::SharedViews::mask);
        for group in self.query_groups_with_mask(text, mask) {
            if let Some(masks) = group.local_masks() {
                observe!(MaskQueries);
                self.search_masked::<EXISTS>(text, scratch, group, masks)?;
                continue;
            }
            if let Some(plan) = group.local_anchors() {
                observe!(AnchorQueries);
                self.search_anchors::<EXISTS>(text, scratch, group, plan)?;
                continue;
            }
            let pipeline = group.search_pipeline(text);
            let view = match &mut shared {
                Some(shared) => shared.apply(pipeline, &mut scratch.projection.text),
                None => pipeline.apply_with(text, &mut scratch.projection.text),
            };
            if view.is_empty() {
                scratch.projection.text.recycle(view);
                continue;
            }
            let epoch = if !FACTS || group.fact_limits.is_empty() {
                None
            } else {
                Some(scratch.begin_facts(facts, group.fact_limits.len()))
            };
            if !DIRECT && group.literal_only() {
                let result = if EXISTS {
                    group
                        .first_literal_rule(&view)
                        .map_or(ControlFlow::Continue(()), ControlFlow::Break)
                } else {
                    group.visit_literal_hits::<true, _>(&view, |hit, _| {
                        if let (Some(epoch), Some(id)) = (epoch, hit.fact)
                            && !facts[id].increment_until(epoch, 1)
                        {
                            return ControlFlow::Continue(());
                        }
                        for id in hit.rules() {
                            scratch.proof(id);
                        }
                        ControlFlow::Continue(())
                    })
                };
                scratch.projection.text.recycle(view);
                result?;
                continue;
            }
            scratch.view(group);
            let update = |segment_id: crate::compiler::SegmentIndex, _: &std::ops::Range<usize>| {
                let segment = group.segment(segment_id);
                let global = group.rule_index(segment.local_rule);
                if segment.negative {
                    scratch.record_veto(segment_id, segment.threshold, global);
                    return ControlFlow::Continue(());
                }
                if !scratch.segments[segment_id.0]
                    .increment_until(scratch.view_epoch, segment.threshold)
                {
                    return ControlFlow::Continue(());
                }
                let proved = scratch.positive_proof(segment, global, rules[global.0].positive);
                if !proved {
                    return ControlFlow::Continue(());
                }
                if EXISTS && !rules[global.0].has_negative {
                    return ControlFlow::Break(global.0);
                }
                if DIRECT {
                    scratch.candidates.push(global);
                    if scratch.candidates.len() == rules.len() {
                        return ControlFlow::Break(global.0);
                    }
                } else {
                    scratch.proof(global);
                }
                ControlFlow::Continue(())
            };
            let result = if let Some(epoch) = epoch {
                group.visit_facts(
                    &view,
                    |idx, limit| facts[idx].already_saturated(epoch, limit),
                    update,
                )
            } else {
                group.visit(&view, update)
            };
            scratch.projection.text.recycle(view);
            result?;
        }
        ControlFlow::Continue(())
    }
}
