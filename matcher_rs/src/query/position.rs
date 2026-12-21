//! Positional evidence and ordering in original input coordinates.

use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use super::Scratch;
use crate::{
    Match,
    compiler::{Compiled, Group},
    views::{Projected, Transform},
};

pub(super) fn raw_threshold(group: &Group) -> Option<usize> {
    if group.pipeline != Transform::NONE
        || !matches!(group.index, crate::search::Index::Literal { .. })
    {
        return None;
    }
    let [segment] = group.segments.as_slice() else {
        return None;
    };
    Some(segment.threshold)
}

pub(super) fn raw_threshold_range(
    group: &Group,
    text: &str,
    threshold: usize,
) -> Option<std::ops::Range<usize>> {
    let mut count = 0;
    let mut start = 0;
    group
        .visit(text, |_, span| {
            if count == 0 {
                start = span.start;
            }
            count += 1;
            if count == threshold {
                ControlFlow::Break(start..span.end)
            } else {
                ControlFlow::Continue(())
            }
        })
        .break_value()
}

// Shared prefixes already carry source spans. For short views that
// often change byte offsets, resolve coordinates only on positive hits.
enum PositionView<'a, 'b> {
    Shared(&'b Projected<'a>),
    Full(Projected<'a>),
    Deferred(Cow<'a, str>),
}

impl PositionView<'_, '_> {
    fn text(&self) -> &str {
        match self {
            Self::Deferred(text) => text,
            Self::Full(view) => &view.text,
            Self::Shared(view) => &view.text,
        }
    }

    fn original(
        &self,
        span: Range<usize>,
        map: &mut impl FnMut(Range<usize>) -> Range<usize>,
    ) -> Range<usize> {
        match self {
            Self::Deferred(Cow::Borrowed(_)) => span,
            Self::Deferred(Cow::Owned(_)) => map(span),
            Self::Full(view) => view.original(span),
            Self::Shared(view) => view.original(span),
        }
    }

    fn recycle(self, scratch: &mut Scratch) {
        match self {
            Self::Deferred(text) => scratch.projection.text.recycle(text),
            Self::Full(view) => view.recycle(&mut scratch.projection),
            Self::Shared(_) => {}
        }
    }
}

impl Compiled {
    pub(crate) fn first(&self, text: &str, scratch: &mut Scratch) -> Option<Match> {
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && group.pipeline == Transform::NONE
            && group.guarded_single_literal().is_some()
        {
            return group
                .visit(text, |segment, span| {
                    let id = group.rules[group.segments[segment].local_rule];
                    ControlFlow::Break(Match {
                        id: rules[id].id(),
                        start: span.start,
                        end: span.end,
                    })
                })
                .break_value();
        }
        if let [group] = self.groups.as_slice()
            && let Some(threshold) = raw_threshold(group)
        {
            return raw_threshold_range(group, text, threshold).map(|range| Match {
                id: rules[group.rules[0]].id(),
                start: range.start,
                end: range.end,
            });
        }
        if let Some(plan) = self.anchor_plan() {
            return self
                .anchor_proofs(text, scratch, plan)
                .min_by_key(|&(start, end, global)| (start, end, rules[global].position_key()))
                .map(|(start, end, global)| Match {
                    id: rules[global].id(),
                    start,
                    end,
                });
        }
        self.proofs::<false>(text, scratch)
            .min_by_key(|&(idx, start, end)| (start, end, rules[idx].position_key()))
            .map(|(idx, start, end)| Match {
                id: rules[idx].id(),
                start,
                end,
            })
    }

    pub(crate) fn all_positions(&self, text: &str, scratch: &mut Scratch, output: &mut Vec<Match>) {
        let rules = self.general_rules();
        if rules.len() == 1 {
            output.extend(self.first(text, scratch));
            return;
        }
        if let Some(plan) = self.anchor_plan() {
            output.extend(
                self.anchor_proofs(text, scratch, plan)
                    .map(|(start, end, global)| Match {
                        id: rules[global].id(),
                        start,
                        end,
                    }),
            );
            return;
        }
        output.extend(
            self.proofs::<true>(text, scratch)
                .map(|(idx, start, end)| Match {
                    id: rules[idx].id(),
                    start,
                    end,
                }),
        );
    }

    // In a first-only query a literal group can contribute at most one
    // winner. All-position queries merge evidence per rule across views.
    fn proofs<'a, const ALL: bool>(
        &'a self,
        text: &str,
        scratch: &'a mut Scratch,
    ) -> impl Iterator<Item = (usize, usize, usize)> + 'a {
        let rules = self.general_rules();
        let veto = self.deferred_veto(text);
        scratch.start(rules.len());
        let mut literal = None;
        let prefix = self.shared_prefixes.project(text);
        let mask = self.shared_prefixes.source_mask(text);
        for group in self.query_groups_with_mask(text, mask) {
            let pipeline = group.search_pipeline(text);
            let pipeline = mask.map_or(pipeline, |m| pipeline.active_suffix(m));
            let view = if !group.literal_only()
                && text.len() <= 64
                && matches!(
                    pipeline,
                    Transform::ROMANIZE | Transform::ROMANIZE_CHAR | Transform::DELETE
                ) {
                PositionView::Deferred(pipeline.apply_with(text, &mut scratch.projection.text))
            } else if let Some((first, base)) = &prefix
                && pipeline.first_stage() == Some(*first)
            {
                base.then((pipeline - *first).canonical(), &mut scratch.projection)
                    .map_or(PositionView::Shared(base), PositionView::Full)
            } else {
                PositionView::Full(pipeline.projected_with(text, &mut scratch.projection))
            };
            if view.text().is_empty() {
                view.recycle(scratch);
                continue;
            }
            if group.literal_only() {
                let projected = match &view {
                    PositionView::Shared(v) => *v,
                    PositionView::Full(v) => v,
                    PositionView::Deferred(_) => unreachable!(),
                };
                if ALL {
                    let _: ControlFlow<()> =
                        group.visit_literal_hits(&projected.text, |hit, span| {
                            let source = projected.original(span);
                            for id in hit.rules() {
                                record_range(
                                    &mut scratch.results,
                                    scratch.query_epoch,
                                    &mut scratch.candidates,
                                    id,
                                    (source.start, source.end),
                                );
                            }
                            ControlFlow::Continue(())
                        });
                } else {
                    super::literals::visit_first_literal(group, projected, &mut literal);
                }
                view.recycle(scratch);
                continue;
            }
            scratch.view(group);
            scratch.positions.begin(group.segments.len());
            let direct = self.direct_proofs() || veto.is_some();
            let mut remaining = group.segments.len() - usize::from(veto.is_some());
            let mut resolve = pipeline.source_ranges(text);
            let mut stop_at = usize::MAX;
            let scan = group.visit(view.text(), |segment_id, span| {
                // Once all thresholds have witnesses, no later hit can start
                // before their last end when the maximum width is accounted
                // for. A veto at the horizon still invalidates the proof.
                let segment = &group.segments[segment_id];
                if span.end >= stop_at && !segment.negative {
                    return ControlFlow::Break(());
                }
                let global = group.rules[segment.local_rule];
                if !scratch.is_vetoed(global) {
                    if segment.negative {
                        if scratch.segments[segment_id]
                            .increment_until(scratch.view_epoch, segment.threshold)
                        {
                            scratch.result(global).vetoed = true;
                            if veto.is_some() {
                                // The only rule has already been disqualified.
                                return ControlFlow::Break(());
                            }
                        }
                    } else {
                        let source = view.original(span.clone(), &mut resolve);
                        let crossed = scratch
                            .positions
                            .entry_or_default(segment_id)
                            .record((source.start, source.end), segment.threshold);
                        if direct && crossed {
                            remaining -= 1;
                            if remaining == 0 {
                                stop_at = span.end.saturating_add(group.index.max_pattern_len());
                            }
                        }
                    }
                }
                ControlFlow::Continue(())
            });
            view.recycle(scratch);
            // A scan that reached EOF has already ruled out every later veto.
            if scan.is_break()
                && let Some(needle) = veto
                && (scratch.is_vetoed(0)
                    || memchr::memmem::find(text.as_bytes(), needle.as_bytes()).is_some())
            {
                scratch.candidates.clear();
                break;
            }
            if scratch.positions.is_empty() {
                continue;
            }
            scratch.position_ranks.begin(group.rules.len());
            for (segment_id, proof) in scratch.positions.drain() {
                let segment = &group.segments[segment_id];
                if let Some(end) = proof.required_end(segment.threshold) {
                    let earliest = proof.first.expect("satisfied segment has evidence");
                    if let Some(id) = segment.canonical_id {
                        let anchor = (earliest.0, earliest.1.max(end));
                        scratch
                            .cross_positions
                            .entry(id)
                            .and_modify(|current| {
                                current.1 = current.1.min(anchor);
                                current.2 = current.2.min(end);
                            })
                            .or_insert((group.rules[segment.local_rule], anchor, end));
                        continue;
                    }
                    let rank = scratch.position_ranks.entry_or_default(segment.local_rule);
                    rank.first = Some(rank.first.map_or(earliest, |current| current.min(earliest)));
                    rank.threshold_end = rank.threshold_end.max(end);
                    rank.satisfied += 1;
                }
            }
            if scratch.position_ranks.is_empty() {
                continue;
            }
            for (local, rank) in scratch.position_ranks.iter() {
                let global = group.rules[local];
                if rank.satisfied != rules[global].positive {
                    continue;
                }
                let (start, first_end) = rank.first.expect("rules require positive evidence");
                let range = (start, first_end.max(rank.threshold_end));
                record_range(
                    &mut scratch.results,
                    scratch.query_epoch,
                    &mut scratch.candidates,
                    global,
                    range,
                );
            }
        }

        if !scratch.cross_positions.is_empty() {
            scratch.position_ranks.begin(rules.len());
            for (_, (global, anchor, threshold_end)) in scratch.cross_positions.drain() {
                let rank = scratch.position_ranks.entry_or_default(global);
                rank.first = Some(rank.first.map_or(anchor, |current| current.min(anchor)));
                rank.threshold_end = rank.threshold_end.max(threshold_end);
                rank.satisfied += 1;
            }
            for (global, rank) in scratch.position_ranks.iter() {
                if rank.satisfied != rules[global].positive {
                    continue;
                }
                let (start, first_end) = rank.first.expect("cross-view proof has evidence");
                let range = (start, first_end.max(rank.threshold_end));
                record_range(
                    &mut scratch.results,
                    scratch.query_epoch,
                    &mut scratch.candidates,
                    global,
                    range,
                );
            }
        }

        let scratch = &*scratch;
        scratch
            .candidates
            .iter()
            .copied()
            .filter(move |&idx| !scratch.is_vetoed(idx))
            .map(move |idx| {
                let (start, end) = scratch
                    .results
                    .get(idx)
                    .and_then(|slot| slot.range)
                    .expect("positioned candidate has a range");
                (idx, start, end)
            })
            .chain(literal.map(|(range, id)| (id, range.start, range.end)))
    }

    fn anchor_proofs<'a>(
        &'a self,
        text: &str,
        scratch: &'a mut Scratch,
        plan: &'a crate::compiler::AnchorPlan,
    ) -> impl Iterator<Item = (usize, usize, usize)> + 'a {
        let group = &self.groups[0];
        let rules = self.general_rules();
        scratch.start(0);
        scratch.positions.begin(plan.term_count());
        let pipeline = group.search_pipeline(text);
        let view = pipeline.projected_with(text, &mut scratch.projection);
        let _: ControlFlow<()> = group.index.occurrences(&view.text, |term, span| {
            // A fixed-width term's first occurrence minimizes both endpoints.
            // Mapping those endpoints to the source preserves their order.
            let hit = scratch.positions.entry_or_default(term);
            if hit.first.is_none() {
                let source = view.original(span);
                hit.first = Some((source.start, source.end));
                scratch.candidates.extend_from_slice(plan.anchored(term));
            }
            ControlFlow::Continue(())
        });
        view.recycle(&mut scratch.projection);

        let scratch = &*scratch;
        scratch.candidates.iter().copied().filter_map(move |local| {
            let global = group.rules[local];
            let (positive, veto) = plan.rule_terms(local).split_at(rules[global].positive);
            if veto
                .iter()
                .any(|&term| scratch.positions.get(term).is_some())
            {
                return None;
            }
            let mut start = usize::MAX;
            let mut end = 0;
            for &term in positive {
                let (a, b) = scratch.positions.get(term)?.first?;
                start = start.min(a);
                end = end.max(b);
            }
            Some((start, end, global))
        })
    }
}

#[derive(Default)]
pub(super) struct ViewRank {
    first: Option<(usize, usize)>,
    threshold_end: usize,
    satisfied: usize,
}

/// Hits arrive in nondecreasing view end order. Projection preserves end order.
/// Keep the earliest interval independently of the threshold witness.
#[derive(Default)]
pub(super) struct SegmentPosition {
    first: Option<(usize, usize)>,
    count: usize,
    end: usize,
}

impl SegmentPosition {
    /// Returns true when this hit first satisfies the threshold.
    pub(super) fn record(&mut self, interval: (usize, usize), threshold: usize) -> bool {
        self.first = Some(
            self.first
                .map_or(interval, |earliest| earliest.min(interval)),
        );
        if self.count < threshold {
            self.count += 1;
            self.end = interval.1;
            if self.count == threshold {
                return true;
            }
        }
        false
    }

    pub(super) fn required_end(&self, threshold: usize) -> Option<usize> {
        (self.count == threshold).then_some(self.end)
    }
}

fn record_range(
    results: &mut [super::scratch::ResultSlot],
    epoch: u32,
    candidates: &mut Vec<usize>,
    id: usize,
    range: (usize, usize),
) {
    let slot = &mut results[id];
    slot.begin(epoch);
    if slot.range.is_none() {
        candidates.push(id);
    }
    slot.range = Some(slot.range.map_or(range, |previous| previous.min(range)));
}
