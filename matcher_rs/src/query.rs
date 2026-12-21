//! Query-specific evidence and scratch storage.

mod literals;
mod position;
mod scratch;
mod seen;
mod slots;

use std::ops::ControlFlow;

use position::{raw_threshold, raw_threshold_range};
pub(crate) use scratch::Scratch;
use scratch::{Count, ensure_len};
pub(crate) use seen::{LiteralBits, Seen};

use crate::{
    SimpleResult,
    compiler::{ALL_GUARDS_ACCEPT_CLASS, Compiled, Group},
    views::ProcessType,
};

impl Compiled {
    pub(crate) fn query_groups<'a>(&'a self, text: &str) -> impl Iterator<Item = &'a Group> {
        self.query_groups_with_mask(text, None)
    }

    fn query_groups_with_mask<'a>(
        &'a self,
        text: &str,
        mask: Option<u8>,
    ) -> impl Iterator<Item = &'a Group> {
        let (mut delete, mut variant_delete) = (None, None);
        self.input_groups(text).iter().filter(move |group| {
            let pipeline = group.pipeline;
            // Combined DELETE rules also belong to the earlier literal
            // pipeline. Exact DELETE can own sole literals; avoid rescanning
            // long inputs.
            if text.len() <= 64
                && pipeline != ProcessType::DELETE
                && pipeline.contains(ProcessType::DELETE)
            {
                let unchanged = if pipeline.contains(ProcessType::VARIANT_NORM) {
                    &mut variant_delete
                } else {
                    &mut delete
                };
                // Reuse the source mask when shared views already computed it.
                if *unchanged.get_or_insert_with(|| match mask {
                    Some(mask) => {
                        mask & (pipeline & (ProcessType::VARIANT_NORM | ProcessType::DELETE)).bits()
                            == 0
                    }
                    None => pipeline.unchanged_through_delete(text),
                }) {
                    return false;
                }
            }
            true
        })
    }

    /// Visits each proven rule once. Returns true if the visitor stopped early.
    pub(crate) fn for_each_match<'a>(
        &'a self,
        text: &str,
        scratch: &mut Scratch,
        on_match: impl FnMut(SimpleResult<'a>) -> bool,
    ) -> bool {
        self.collect_candidates(text, scratch);
        self.matches(scratch).any(on_match)
    }

    fn collect_candidates(&self, text: &str, scratch: &mut Scratch) {
        let _ = self.search::<false>(text, scratch);
    }

    fn matches<'a, 's>(
        &'a self,
        scratch: &'s Scratch,
    ) -> impl Iterator<Item = SimpleResult<'a>> + 's
    where
        'a: 's,
    {
        let rules = self.general_rules();
        scratch
            .candidates
            .iter()
            .copied()
            .filter(|&idx| self.final_candidates() || !scratch.is_vetoed(idx))
            .map(|idx| rules[idx].matching())
    }

    pub(crate) fn any<'a>(&'a self, text: &str, scratch: &mut Scratch) -> Option<SimpleResult<'a>> {
        let rules = self.general_rules();
        if let ControlFlow::Break(witness) = self.search::<true>(text, scratch) {
            return Some(rules[witness].matching());
        }
        scratch
            .candidates
            .iter()
            .copied()
            .find(|&idx| !scratch.is_vetoed(idx))
            .map(|idx| rules[idx].matching())
    }

    pub(crate) fn all<'a>(
        &'a self,
        text: &str,
        scratch: &mut Scratch,
        output: &mut Vec<SimpleResult<'a>>,
    ) {
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && let Some(threshold) = raw_threshold(group)
        {
            if raw_threshold_range(group, text, threshold).is_some() {
                output.push(rules[group.rules[0]].matching());
            }
            return;
        }
        if let [group] = self.groups.as_slice()
            && let Some(guards) = group.guarded_single_literal()
        {
            let view = group.pipeline.apply(text);
            let classes = group.observed_guard_classes(&view);
            if classes & ALL_GUARDS_ACCEPT_CLASS != 0 {
                output.extend(group.rules.iter().map(|&rule| rules[rule].matching()));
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
                    .map(|(&rule, _)| rules[rule].matching()),
            );
            return;
        }
        self.collect_candidates(text, scratch);
        output.extend(self.matches(scratch));
    }

    // Only a single raw rule can defer a veto. On short inputs an extra
    // scan is more expensive than finishing the original enumeration.
    fn deferred_veto(&self, text: &str) -> Option<&str> {
        if text.len() < 4096 {
            None
        } else {
            self.raw_veto()
        }
    }

    fn search<const EXISTS: bool>(&self, text: &str, scratch: &mut Scratch) -> ControlFlow<usize> {
        if let Some(plan) = self.rule_masks() {
            // The masks already resolve every veto. No result slots or
            // per-view counters are needed, even for exhaustive queries.
            scratch.candidates.clear();
            return self.search_masked::<EXISTS>(text, scratch, plan);
        }
        scratch.start(if !EXISTS && self.direct_proofs() {
            0
        } else {
            self.rule_count()
        });
        if let Some(veto) = self.deferred_veto(text) {
            // The direct evaluator stops on the sole positive proof. Check
            // the whole document before allowing that candidate to escape.
            let proof =
                self.search_views::<false, false, false, true>(text, scratch, &mut Vec::new());
            // Skip the impossible prefix before setting up a substring
            // search. Parsed veto literals are always nonempty.
            if proof.is_break()
                && memchr::memchr(veto.as_bytes()[0], text.as_bytes()).is_some_and(|start| {
                    memchr::memmem::find(&text.as_bytes()[start..], veto.as_bytes()).is_some()
                })
            {
                scratch.candidates.clear();
                return ControlFlow::Continue(());
            }
            return proof;
        }
        // A short input has little opportunity to repeat a high-fanout
        // occurrence. Choose the direct path before touching fact scratch.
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
        plan: &crate::compiler::RuleMasks,
    ) -> ControlFlow<usize> {
        let group = &self.groups[0];
        let view = group
            .search_pipeline(text)
            .apply_with(text, &mut scratch.projection.text);
        let mut masks = [plan.initial[0], plan.initial[1], plan.initial[2], 0];
        let found = group.index.occurrences(&view, |term, _| {
            let hit = plan.patterns[term];
            masks[0] |= hit[0];
            masks[1] |= hit[1];
            masks[2] |= hit[2];
            masks[3] |= hit[3];
            // A veto-free rule is final as soon as its positive lanes agree.
            if EXISTS && plan.no_veto != 0 {
                let proved = masks[0] & masks[1] & masks[2] & plan.no_veto;
                if proved != 0 {
                    return ControlFlow::Break(group.rules[proved.trailing_zeros() as usize]);
                }
            }
            ControlFlow::Continue(())
        });
        scratch.projection.text.recycle(view);
        if found.is_break() {
            return found;
        }
        let mut proved = masks[0] & masks[1] & masks[2] & !masks[3];
        if EXISTS && proved != 0 {
            return ControlFlow::Break(group.rules[proved.trailing_zeros() as usize]);
        }
        while proved != 0 {
            scratch
                .candidates
                .push(group.rules[proved.trailing_zeros() as usize]);
            proved &= proved - 1;
        }
        ControlFlow::Continue(())
    }

    fn search_anchors(
        &self,
        text: &str,
        scratch: &mut Scratch,
        plan: &crate::compiler::AnchorPlan,
    ) -> ControlFlow<usize> {
        let group = &self.groups[0];
        scratch.view(group);
        let epoch = scratch.view_epoch;
        let view = group
            .search_pipeline(text)
            .apply_with(text, &mut scratch.projection.text);
        let _: ControlFlow<()> = group.index.occurrences(&view, |term, _| {
            // Every term has a distinct single-term segment. Reuse the
            // segment epochs as a dense presence table for this view.
            let seen = &mut scratch.segments[term];
            if seen.epoch != epoch {
                seen.epoch = epoch;
                scratch.candidates.extend_from_slice(plan.anchored(term));
            }
            ControlFlow::Continue(())
        });
        scratch.projection.text.recycle(view);
        let seen = &scratch.segments;
        let rules = self.general_rules();
        scratch.candidates.retain(|&local| {
            let (positive, veto) = plan
                .rule_terms(local)
                .split_at(rules[group.rules[local]].positive);
            positive.iter().all(|&t| seen[t].epoch == epoch)
                && veto.iter().all(|&t| seen[t].epoch != epoch)
        });
        for local in &mut scratch.candidates {
            *local = group.rules[*local];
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
        } else if let Some(plan) = self.anchor_plan() {
            self.search_anchors(text, scratch, plan)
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
                scratch.fact_epoch = scratch.fact_epoch.wrapping_add(1);
                if scratch.fact_epoch == 0 {
                    facts.clear();
                    scratch.fact_epoch = 1;
                }
                ensure_len(facts, group.fact_limits.len());
                Some(scratch.fact_epoch)
            };
            if !DIRECT && group.literal_only() {
                let result = if EXISTS {
                    group
                        .first_literal_rule(&view)
                        .map_or(ControlFlow::Continue(()), ControlFlow::Break)
                } else {
                    group.visit_literal_hits(&view, |hit, _| {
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
            let update = |segment_id: usize, _: &std::ops::Range<usize>| {
                let segment = &group.segments[segment_id];
                if !scratch.segments[segment_id]
                    .increment_until(scratch.view_epoch, segment.threshold)
                {
                    return ControlFlow::Continue(());
                }
                let global = group.rules[segment.local_rule];
                if segment.negative {
                    scratch.result(global).vetoed = true;
                    return ControlFlow::Continue(());
                }
                let proved = scratch.positive_proof(segment, global, rules[global].positive);
                if !proved {
                    return ControlFlow::Continue(());
                }
                if EXISTS && !rules[global].has_negative {
                    return ControlFlow::Break(global);
                }
                if DIRECT {
                    scratch.candidates.push(global);
                    if scratch.candidates.len() == rules.len() {
                        return ControlFlow::Break(global);
                    }
                } else {
                    scratch.proof(global);
                }
                ControlFlow::Continue(())
            };
            let result = if let Some(epoch) = epoch {
                group.visit_facts(
                    &view,
                    |idx, limit| {
                        let fact = &mut facts[idx];
                        if fact.epoch == epoch && fact.value >= limit {
                            return true;
                        }
                        fact.increment_until(epoch, limit);
                        false
                    },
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
