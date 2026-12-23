//! General rule evaluation for witnesses and IDs.
use super::{Scratch, contains_veto, raw_threshold, raw_threshold_range, scratch::Count};
use crate::{RuleId, compiler::Compiled, syntax::boundary::BOTH_EDGES};
use std::ops::ControlFlow;

// Query intent is independent of whether views and term counts are shared.
pub(super) trait QueryMode {
    const WITNESS: bool = false;
    const DIRECT: bool = false;
}

struct Witness;
struct Collect;
struct Direct;

impl QueryMode for Witness {
    const WITNESS: bool = true;
}

impl QueryMode for Collect {}

impl QueryMode for Direct {
    const DIRECT: bool = true;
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
        if let ControlFlow::Break(witness) = self.search::<Witness>(text, scratch) {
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
            scratch.start();
            if group.visit_direct_ids(blocks, |id| scratch.proof(id)) {
                output.extend(self.matches(scratch));
                return;
            }
        }
        let _ = self.search::<Collect>(text, scratch);
        output.extend(self.matches(scratch));
    }

    fn search<Q: QueryMode>(&self, text: &str, scratch: &mut Scratch) -> ControlFlow<usize> {
        if let Some(plan) = self.rule_masks() {
            // The masks already resolve every veto. No result slots or
            // per-view counters are needed, even for exhaustive queries.
            scratch.candidates.clear();
            return self.search_masked::<Q>(text, scratch, &self.groups[0], plan);
        }
        if let Some(plan) = self.anchor_plan() {
            // Every nomination is fully verified before it becomes a result.
            scratch.candidates.clear();
            scratch.anchors.clear();
            for (group, plan) in self.groups.iter().zip(plan) {
                self.search_anchors::<Q>(text, scratch, group, plan)?;
            }
            return ControlFlow::Continue(());
        }
        scratch.start();
        if let Some(veto) = self.deferred_veto(text) {
            // The direct evaluator stops on the sole positive proof. Check
            // the whole document before allowing that candidate to escape.
            let proof = self.search_views::<Direct, false, false>(text, scratch, &mut Vec::new());
            if proof.is_break() && contains_veto(text, veto) {
                scratch.candidates.clear();
                return ControlFlow::Continue(());
            }
            return proof;
        }
        const MIN_FACT_INPUT: usize = 64;
        if !self.has_shared_facts || text.len() < MIN_FACT_INPUT {
            return self.search_inner::<Q, false>(text, scratch, &mut Vec::new());
        }
        let mut facts = std::mem::take(&mut scratch.facts);
        let result = self.search_inner::<Q, true>(text, scratch, &mut facts);
        scratch.facts = facts;
        result
    }

    fn search_masked<Q: QueryMode>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        group: &crate::compiler::Group,
        plan: &crate::compiler::RuleMasks,
    ) -> ControlFlow<usize> {
        let view = group
            .search_pipeline(text)
            .apply_with(text, &mut scratch.projection.text);
        let mut proved = plan.prove(&group.index, &view, Q::WITNESS);
        scratch.projection.text.recycle(view);
        if Q::WITNESS && proved != 0 {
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

    fn search_inner<Q: QueryMode, const FACTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        facts: &mut Vec<Count>,
    ) -> ControlFlow<usize> {
        if !Q::WITNESS && self.direct_proofs() {
            // One view and no vetoes: each completed rule can be recorded once.
            self.search_views::<Direct, FACTS, false>(text, scratch, facts)
        } else if self.shared_prefixes.is_empty() {
            self.search_views::<Q, FACTS, false>(text, scratch, facts)
        } else {
            self.search_views::<Q, FACTS, true>(text, scratch, facts)
        }
    }

    fn search_views<Q: QueryMode, const FACTS: bool, const SHARED: bool>(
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
                self.search_masked::<Q>(text, scratch, group, masks)?;
                continue;
            }
            if let Some(plan) = group.local_anchors() {
                self.search_anchors::<Q>(text, scratch, group, plan)?;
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
            if !Q::DIRECT && group.literal_only() {
                let result = if Q::WITNESS {
                    group
                        .any_literal_rule(&view)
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
                if Q::WITNESS && !rules[global.0].has_negative {
                    return ControlFlow::Break(global.0);
                }
                if Q::DIRECT {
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
