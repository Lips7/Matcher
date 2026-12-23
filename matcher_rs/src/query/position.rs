use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use super::{
    Scratch, raw_threshold, raw_threshold_range,
    stream::{Goal, Stream},
};
use crate::{
    Match,
    compiler::{Compiled, Group, LocalRuleIndex, RuleIndex, SegmentIndex},
    views::{Projected, Transform},
};

// A fixed literal's first transformed occurrence has its earliest source
// range, including matches inside an expanded scalar.
fn visit_stream_ranges(
    group: &Group,
    dfa: &aho_corasick::dfa::DFA,
    text: &str,
    bitmap: &mut super::Bitmap,
    mut emit: impl FnMut(usize, Range<usize>),
) {
    let mut remaining = group.literal_count();
    let mut seen = super::Seen::new(remaining, bitmap);
    let _ = group
        .pipeline
        .scan_dfa::<false>(dfa, text, |pattern, prefix, skip, len| {
            if seen.insert(pattern) {
                emit(
                    pattern,
                    group.pipeline.source_range_from_end(prefix, skip, len),
                );
                remaining -= 1;
                if remaining == 0 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
}

fn scan_stream_positions<'a>(
    group: &'a Group,
    text: &str,
    groups: &mut std::iter::Peekable<impl Iterator<Item = &'a Group>>,
    scratch: &mut Scratch,
) -> bool {
    let mut record = |owner: &Group, pattern, span: Range<usize>| {
        for id in owner.pattern_rules(pattern) {
            record_range(
                &mut scratch.results,
                scratch.query_epoch,
                &mut scratch.candidates,
                id,
                (span.start, span.end),
            );
        }
    };
    let stream = group.exhaustive_stream(text, Goal::Positions, groups);
    if let Stream::Pair(next, dfa, other) = stream {
        let base = group.literal_count();
        let mut remaining = base + next.literal_count();
        let mut seen = super::Seen::new(remaining, &mut scratch.patterns);
        let _ = Transform::scan_pair::<false, _>(
            dfa,
            other,
            text,
            |stage, pattern, prefix, skip, len| {
                let (owner, key) = if stage == Transform::DELETE {
                    (group, pattern)
                } else {
                    (next, base + pattern)
                };
                if seen.insert(key) {
                    record(
                        owner,
                        pattern,
                        stage.source_range_from_end(prefix, skip, len),
                    );
                    remaining -= 1;
                    if remaining == 0 {
                        return ControlFlow::Break(());
                    }
                }
                ControlFlow::Continue(())
            },
        );
        return true;
    }
    if let Stream::Single(dfa) = stream {
        visit_stream_ranges(group, dfa, text, &mut scratch.patterns, |pattern, span| {
            record(group, pattern, span);
        });
        return true;
    }
    group.scan_shifts(
        text,
        groups,
        Goal::Positions,
        Transform::source_range_from_end,
        record,
    )
}

fn collect_literal_positions(group: &Group, projected: &Projected<'_>, scratch: &mut Scratch) {
    let mut facts = std::mem::take(&mut scratch.facts);
    let epoch = scratch.begin_facts(&mut facts, group.fact_limits.len());
    let mut remaining = group.literal_count();
    let _: ControlFlow<()> = group.visit_literal_hits::<true, _>(&projected.text, |hit, span| {
        // For a fixed literal, later occurrences cannot improve
        // its source range. Other alternatives still compete.
        if let Some(id) = hit.fact {
            if !facts[id].increment_until(epoch, 1) {
                return ControlFlow::Continue(());
            }
            remaining -= 1;
        }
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
        // A literal without a fact keeps the scan open.
        if remaining == 0 {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    });
    scratch.facts = facts;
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

    fn projected(&self) -> &Projected<'_> {
        match self {
            Self::Shared(view) => view,
            Self::Full(view) => view,
            Self::Deferred(_) => unreachable!(),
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
        // Every proof spans at least one occurrence. The earliest occurrence
        // already wins if its first subscriber is unconditional. Equal spans
        // share one pattern and subscribers follow ascending rule ID order.
        if let Some(group) = self.direct_majority_identity(text) {
            let (start, end, pattern) = group.index.earliest_pattern(text)?;
            if let Some(id) = group.direct_hit(pattern) {
                return Some(Match {
                    start,
                    end,
                    id: rules[id.0].id(),
                });
            }
            // No indexed term (including a veto) starts before this hit.
            // Keep the preceding scalar for left-boundary guards.
            if start > 0 && group.pipeline == Transform::NONE {
                let base = text.floor_char_boundary(start - 1);
                let mut hit = self.first_proof(&text[base..], scratch)?;
                hit.start += base;
                hit.end += base;
                return Some(hit);
            }
        }
        self.first_proof(text, scratch)
    }

    fn first_proof(&self, text: &str, scratch: &mut Scratch) -> Option<Match> {
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && group.pipeline == Transform::NONE
            && group.guarded_single_literal().is_some()
        {
            return group
                .visit(text, |segment, span| {
                    let id = group.rule_index(group.segment(segment).local_rule).0;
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
                id: rules[group.rules[0].0].id(),
                start: range.start,
                end: range.end,
            });
        }
        if let Some(plan) = self.anchor_plan() {
            let mut first = None;
            self.anchor_proofs::<true>(text, scratch, plan, |hit| {
                let key = |m: &Match| (m.start, m.end, m.id);
                if first.as_ref().is_none_or(|old| key(&hit) < key(old)) {
                    first = Some(hit);
                }
            });
            return first;
        }
        self.proofs::<false>(text, scratch)
            .min_by_key(|&(idx, start, end)| (start, end, rules[idx].id()))
            .map(|(idx, start, end)| Match {
                id: rules[idx].id(),
                start,
                end,
            })
    }

    pub(crate) fn all_positions(&self, text: &str, scratch: &mut Scratch, output: &mut Vec<Match>) {
        let rules = self.general_rules();
        if let Some(plan) = self.anchor_plan() {
            self.anchor_proofs::<false>(text, scratch, plan, |hit| output.push(hit));
            return;
        }
        if let [group] = self.groups.as_slice()
            && group.single_posting_literals()
            && let Some(dfa) = group.stream_dfa(text, Goal::Positions)
        {
            visit_stream_ranges(group, dfa, text, &mut scratch.patterns, |pattern, span| {
                for id in group.pattern_rules(pattern) {
                    output.push(Match {
                        id: rules[id.0].id(),
                        start: span.start,
                        end: span.end,
                    });
                }
            });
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
        scratch.start();
        let mut literal = None;
        let stage = self.shared_prefixes.projection_stage(text);
        let mut prefix = None;
        let mask = self.shared_prefixes.source_mask(text);
        let mut groups = self.query_groups_with_mask(text, mask).peekable();
        while let Some(group) = groups.next() {
            if ALL && scan_stream_positions(group, text, &mut groups, scratch) {
                continue;
            }
            let pipeline = group.search_pipeline(text);
            let pipeline = mask.map_or(pipeline, |m| pipeline.active_suffix(m));
            let view = if group.local_anchors().is_none()
                && !group.literal_only()
                && text.len() <= 64
                && matches!(pipeline, Transform::ROMANIZE_COMPACT | Transform::DELETE)
            {
                PositionView::Deferred(pipeline.apply_with(text, &mut scratch.projection.text))
            } else if let Some(first) = stage
                && pipeline.shareable_first_stage() == Some(first)
            {
                // Filters and streaming groups may bypass projection entirely.
                let base = prefix.get_or_insert_with(|| first.projected(text));
                base.then(pipeline.without(first), &mut scratch.projection)
                    .map_or(PositionView::Shared(base), PositionView::Full)
            } else {
                PositionView::Full(pipeline.projected_with(text, &mut scratch.projection))
            };
            if view.text().is_empty() {
                view.recycle(scratch);
                continue;
            }
            if let Some(plan) = group.local_anchors() {
                observe!(AnchorQueries);
                self.scan_anchor_positions(
                    group,
                    plan,
                    view.projected(),
                    scratch,
                    |scratch, id, range| {
                        record_range(
                            &mut scratch.results,
                            scratch.query_epoch,
                            &mut scratch.candidates,
                            id,
                            (range.start, range.end),
                        );
                    },
                );
                view.recycle(scratch);
                continue;
            }
            if group.literal_only() {
                let projected = view.projected();
                if ALL {
                    collect_literal_positions(group, projected, scratch);
                } else {
                    super::literals::visit_first_literal(group, projected, &mut literal);
                }
                view.recycle(scratch);
                continue;
            }
            scratch.view(group);
            scratch.positions.clear();
            let direct = self.direct_proofs() || veto.is_some();
            let mut remaining = group.segments.len() - usize::from(veto.is_some());
            let mut resolve = pipeline.source_ranges(text);
            let mut stop_at = usize::MAX;
            let scan = group.visit(view.text(), |segment_id, span| {
                // Once all thresholds have witnesses, no later hit can start
                // before their last end when the maximum width is accounted
                // for. A veto at the horizon still invalidates the proof.
                let segment = group.segment(segment_id);
                if span.end >= stop_at && !segment.negative {
                    return ControlFlow::Break(());
                }
                let global = group.rule_index(segment.local_rule);
                if !scratch.is_vetoed(global.0) {
                    if segment.negative {
                        if scratch.record_veto(segment_id, segment.threshold, global)
                            && veto.is_some()
                        {
                            return ControlFlow::Break(());
                        }
                    } else {
                        let source = view.original(span.clone(), &mut resolve);
                        let crossed = scratch
                            .positions
                            .entry_or_default(segment_id.0)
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
                && (scratch.is_vetoed(0) || super::contains_veto(text, needle))
            {
                scratch.candidates.clear();
                break;
            }
            if scratch.positions.is_empty() {
                continue;
            }
            scratch.position_ranks.clear();
            for (segment_id, proof) in scratch.positions.drain() {
                let segment = group.segment(SegmentIndex(segment_id));
                if let Some(end) = proof.required_end(segment.threshold) {
                    let earliest = proof.first.expect("satisfied segment has evidence");
                    if let Some(id) = segment.canonical_id {
                        let anchor = (earliest.0, earliest.1.max(end));
                        let slot = scratch.cross_positions.entry_or_default(id.index());
                        if let Some(prior) = slot {
                            prior.anchor = prior.anchor.min(anchor);
                            prior.end = prior.end.min(end);
                        } else {
                            *slot = Some(CrossPosition {
                                rule: group.rule_index(segment.local_rule),
                                anchor,
                                end,
                            });
                        }
                        continue;
                    }
                    scratch
                        .position_ranks
                        .entry_or_default(segment.local_rule.0)
                        .add(earliest, end);
                }
            }
            scratch.finish_positions(rules, |local| group.rule_index(LocalRuleIndex(local)));
        }

        if !scratch.cross_positions.is_empty() {
            scratch.position_ranks.clear();
            for proof in scratch.cross_positions.drain().filter_map(|(_, slot)| slot) {
                scratch
                    .position_ranks
                    .entry_or_default(proof.rule.0)
                    .add(proof.anchor, proof.end);
            }
            scratch.finish_positions(rules, RuleIndex);
        }

        let scratch = &*scratch;
        scratch
            .candidates
            .iter()
            .copied()
            .map(|idx| idx.0)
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
}

pub(super) struct CrossPosition {
    rule: RuleIndex,
    anchor: (usize, usize),
    end: usize,
}

#[derive(Default)]
pub(super) struct ViewRank {
    first: Option<(usize, usize)>,
    threshold_end: usize,
    satisfied: usize,
}

impl ViewRank {
    fn add(&mut self, anchor: (usize, usize), end: usize) {
        self.first = Some(self.first.map_or(anchor, |first| first.min(anchor)));
        self.threshold_end = self.threshold_end.max(end);
        self.satisfied += 1;
    }
}

impl Scratch {
    fn finish_positions(
        &mut self,
        rules: &[crate::compiler::CompiledRule],
        global_id: impl Fn(usize) -> RuleIndex,
    ) {
        if self.position_ranks.is_empty() {
            return;
        }
        for (id, rank) in self.position_ranks.iter() {
            let global = global_id(id);
            if rank.satisfied == rules[global.0].positive {
                let (start, end) = rank.first.expect("satisfied rules have positive evidence");
                record_range(
                    &mut self.results,
                    self.query_epoch,
                    &mut self.candidates,
                    global,
                    (start, end.max(rank.threshold_end)),
                );
            }
        }
    }
}

// Hits arrive in nondecreasing view end order. Projection preserves end order.
// Keep the earliest interval independently of the threshold witness.
#[derive(Default)]
pub(super) struct SegmentPosition {
    pub(super) first: Option<(usize, usize)>,
    count: usize,
    end: usize,
}

impl SegmentPosition {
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
    results: &mut Vec<super::scratch::ResultSlot>,
    epoch: u32,
    candidates: &mut Vec<RuleIndex>,
    id: RuleIndex,
    range: (usize, usize),
) {
    let slot = super::scratch::ResultSlot::touch(results, id.0, epoch);
    if slot.range.is_none() {
        candidates.push(id);
    }
    slot.range = Some(slot.range.map_or(range, |previous| previous.min(range)));
}
