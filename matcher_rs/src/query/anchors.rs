//! Anchor nominations share a plan. ID queries count terms, while position
//! queries keep the endpoints needed to reconstruct the original range.
use super::{Scratch, scratch::Progress};
use crate::{
    Match, RuleId,
    compiler::{AnchorPlan, GeneralRules, Group},
    search::IdScan,
    views::Projected,
};
use std::ops::ControlFlow;

impl GeneralRules {
    pub(super) fn search_anchors(
        &self,
        view: &str,
        scratch: &mut Scratch,
        group: &Group,
        plan: &AnchorPlan,
        mut output: Option<&mut Vec<RuleId>>,
    ) -> ControlFlow<usize> {
        let epoch = scratch.begin_terms();
        // A witness can return before draining earlier nominations.
        scratch.anchors.clear();
        if scratch.segments.len() < plan.thresholds.len() {
            scratch
                .segments
                .resize_with(plan.thresholds.len(), Default::default);
        }
        let delivery = if output.is_none() {
            plan.witness
        } else {
            IdScan::Buffered
        };
        let scan = |term: usize| {
            // All subscribers of a term require the same count.
            if scratch.segments[term].increment_until(epoch, plan.thresholds[term])
                == Progress::Reached
            {
                let nominated = plan.anchored(term);
                if nominated.is_empty() {
                    return ControlFlow::Continue(());
                }
                // The anchor can arrive after every other required term.
                if delivery != IdScan::Buffered {
                    for &local in nominated {
                        let id = group.rule_index(local).0;
                        let terms = plan.rule_terms(local);
                        if terms.len() == 1
                            || (!self.rules[id].has_negative
                                && terms[1..].iter().all(|&t| {
                                    scratch.segments[t].reached(epoch, plan.thresholds[t])
                                }))
                        {
                            return ControlFlow::Break(id);
                        }
                    }
                }
                scratch.anchors.extend_from_slice(nominated);
            }
            ControlFlow::Continue(())
        };
        let found = group.index.scan_ids(view, delivery, scan);
        found?;
        let seen = &scratch.segments;
        let rules = &self.rules;
        for local in scratch.anchors.drain(..) {
            let global = group.rule_index(local);
            let (positive, veto) = plan.rule_terms(local).split_at(rules[global.0].positive);
            let satisfied = |&t: &usize| seen[t].reached(epoch, plan.thresholds[t]);
            if !positive[1..].iter().all(satisfied) {
                continue;
            }
            if veto.iter().any(satisfied) {
                continue;
            }
            let Some(out) = output.as_deref_mut() else {
                return ControlFlow::Break(global.0);
            };
            out.push(rules[global.0].id());
        }
        ControlFlow::Continue(())
    }

    // Verify the secondary conditions against the whole view. A secondary
    // hit in the prefix may itself start an earlier proof, so fall back.
    fn first_anchor(&self, group: &Group, plan: &AnchorPlan, text: &str) -> Option<Match> {
        if plan.checks.is_empty() {
            return None;
        }
        let rules = &self.rules;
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

    pub(super) fn scan_anchor_positions<const ALL: bool>(
        &self,
        group: &Group,
        plan: &AnchorPlan,
        view: &Projected<'_>,
        scratch: &mut Scratch,
        mut emit: impl FnMut(Match),
    ) {
        let rules = &self.rules;
        if !ALL
            && view.text.len() >= crate::search::MIN_BLOCK_BYTES
            && view.has_identity_offsets()
            && let Some(hit) = self.first_anchor(group, plan, &view.text)
        {
            emit(hit);
            return;
        }
        scratch.positions.clear();
        let _: ControlFlow<()> = group.index.group_hits(&view.text, |term, span| {
            let hit = scratch.positions.entry_or_default(term);
            // A term is a fixed-width pattern. Once its count is met,
            // later hits cannot improve either endpoint.
            if hit.required_end().is_none() {
                hit.record((span.start, span.end), plan.thresholds[term]);
            }
            ControlFlow::Continue(())
        });

        // The active positions already enumerate candidate anchors. Reuse
        // their endpoints and project only after all other conditions pass.
        for (term, anchor) in scratch.positions.iter() {
            let Some(completion) = anchor.required_end() else {
                continue;
            };
            'candidate: for &local in plan.anchored(term) {
                let global = group.rule_index(local);
                let rule = &rules[global.0];
                let (positive, veto) = plan.rule_terms(local).split_at(rule.positive);
                let proof = |term: usize| {
                    let pos = scratch.positions.get(term)?;
                    Some((pos.first.0, pos.required_end()?))
                };
                if veto.iter().any(|&term| proof(term).is_some()) {
                    continue;
                }
                let mut start = anchor.first.0;
                let mut end = completion;
                for &term in &positive[1..] {
                    let Some((a, b)) = proof(term) else {
                        continue 'candidate;
                    };
                    start = start.min(a);
                    end = end.max(b);
                }
                let range = view.original(start..end);
                emit(Match {
                    id: rule.id(),
                    start: range.start,
                    end: range.end,
                });
            }
        }
    }
}
