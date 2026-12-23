//! Anchor nominations share a plan. ID queries count terms, while position
//! queries keep the endpoints needed to reconstruct the original range.
use super::Scratch;
use crate::{
    Match,
    compiler::{AnchorPlan, Compiled, Group, RuleIndex},
    views::Projected,
};
use std::ops::{ControlFlow, Range};

impl Compiled {
    pub(super) fn search_anchors<const EXISTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        group: &Group,
        plan: &AnchorPlan,
    ) -> ControlFlow<usize> {
        scratch.begin_terms(plan.thresholds.len());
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

    // Verify the secondary conditions against the whole view. A secondary
    // hit in the prefix may itself start an earlier proof, so fall back.
    fn first_anchor(&self, group: &Group, plan: &AnchorPlan, text: &str) -> Option<Match> {
        if plan.checks.is_empty() {
            return None;
        }
        let rules = self.general_rules();
        let mut best: Option<Match> = None;
        let mut budget = 8;
        let mut checked = [None; AnchorPlan::MAX_CHECKS];
        let width = group.index.max_pattern_len();
        let prefix = &text[..text.floor_char_boundary(256)];
        let scan = group.index.occurrences(prefix, |term, span| {
            if best.as_ref().is_some_and(|m| span.end > m.start + width) {
                return ControlFlow::Break(true);
            }
            if plan.checks.iter().any(|&(id, _)| id == term) {
                return ControlFlow::Break(false);
            }
            'rule: for &local in plan.anchored(term) {
                if budget == 0 {
                    return ControlFlow::Break(false);
                }
                budget -= 1;
                let rule = &rules[group.rule_index(local).0];
                let mut end = span.end;
                if plan.thresholds[term] > 1 {
                    if plan.thresholds[term] != 2 {
                        return ControlFlow::Break(false);
                    }
                    let Some(next) = memchr::memmem::find(
                        &text.as_bytes()[span.start + 1..],
                        &text.as_bytes()[span.clone()],
                    ) else {
                        continue;
                    };
                    end += next + 1;
                }
                for (i, &other) in plan.rule_terms(local).iter().enumerate().skip(1) {
                    let slot = plan.checks.iter().position(|&(id, _)| id == other).unwrap();
                    let check = &plan.checks[slot].1;
                    let found = *checked[slot].get_or_insert_with(|| {
                        memchr::memmem::find(text.as_bytes(), check.as_bytes())
                    });
                    if i < rule.positive {
                        let Some(at) = found else {
                            continue 'rule;
                        };
                        if at < span.start {
                            return ControlFlow::Break(false);
                        }
                        end = end.max(at + check.len());
                    } else if found.is_some() {
                        continue 'rule;
                    }
                }
                let id = rule.id();
                if best
                    .as_ref()
                    .is_none_or(|m| (span.start, end, id) < (m.start, m.end, m.id))
                {
                    best = Some(Match {
                        id,
                        start: span.start,
                        end,
                    });
                }
            }
            ControlFlow::Continue(())
        });
        if scan == ControlFlow::Break(false) {
            return None;
        }
        best.filter(|m| m.start + width <= prefix.len())
    }

    pub(super) fn anchor_proofs<const FIRST: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        plans: &[AnchorPlan],
        mut emit: impl FnMut(Match),
    ) {
        let rules = self.general_rules();
        observe!(AnchorQueries);
        for (group, plan) in self.groups.iter().zip(plans) {
            let view = group
                .search_pipeline(text)
                .projected_with(text, &mut scratch.projection);
            if FIRST
                && view.text.len() >= crate::search::MIN_BLOCK_BYTES
                && view.has_identity_offsets()
                && let Some(hit) = self.first_anchor(group, plan, &view.text)
            {
                emit(hit);
                view.recycle(&mut scratch.projection);
                continue;
            }
            self.scan_anchor_positions(group, plan, &view, scratch, |_, global, range| {
                emit(Match {
                    id: rules[global.0].id(),
                    start: range.start,
                    end: range.end,
                });
            });
            view.recycle(&mut scratch.projection);
        }
    }
    pub(super) fn scan_anchor_positions(
        &self,
        group: &Group,
        plan: &AnchorPlan,
        view: &Projected<'_>,
        scratch: &mut Scratch,
        mut emit: impl FnMut(&mut Scratch, RuleIndex, Range<usize>),
    ) {
        let rules = self.general_rules();
        scratch.anchors.clear();
        scratch.positions.clear();
        let _: ControlFlow<()> = group.index.group_hits(&view.text, |term, span| {
            let hit = scratch.positions.entry_or_default(term);
            let threshold = plan.thresholds[term];
            // Projection is monotone. Translate the combined endpoints only
            // for accepted rules, after counts and vetoes are final.
            if hit.required_end(threshold).is_none()
                && hit.record((span.start, span.end), threshold)
            {
                scratch.anchors.extend_from_slice(plan.anchored(term));
            }
            ControlFlow::Continue(())
        });

        observe!(AnchorNominations, scratch.anchors.len());
        'candidate: for i in 0..scratch.anchors.len() {
            let local = scratch.anchors[i];
            let proof = |term: usize| {
                let pos = scratch.positions.get(term)?;
                Some((pos.first?.0, pos.required_end(plan.thresholds[term])?))
            };

            observe!(AnchorChecks);
            let global = group.rule_index(local);
            let rule = &rules[global.0];
            let (positive, veto) = plan.rule_terms(local).split_at(rule.positive);
            if veto.iter().any(|&term| proof(term).is_some()) {
                observe!(AnchorVetoes);
                continue;
            }
            let mut start = usize::MAX;
            let mut end = 0;
            for &term in positive {
                let Some((a, b)) = proof(term) else {
                    continue 'candidate;
                };
                start = start.min(a);
                end = end.max(b);
            }
            observe!(AnchorAccepted);
            let range = view.original(start..end);
            emit(scratch, global, range);
        }
    }
}
