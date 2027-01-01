mod tiles;

use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use super::{
    Goal, Scratch,
    joined::{Coverage, ScanView},
    scratch::Progress,
};
use crate::{
    Match,
    compiler::{Compiled, Evidence, Group, PositionCheck},
    views::{Projected, Transform},
};

// A literal's first occurrence has its earliest source range. One
// document set covers the entire projection, including overlapping tiles.
struct LiteralPositions<'a> {
    group: &'a Group,
    seen: super::Seen<'a>,
    remaining: usize,
}

impl<'a> LiteralPositions<'a> {
    fn new(group: &'a Group, bitmap: &'a mut super::Bitmap) -> Self {
        let remaining = group.literal_count();
        Self {
            group,
            seen: super::Seen::new(remaining, bitmap),
            remaining,
        }
    }

    fn scan(
        &mut self,
        text: &str,
        map: impl Fn(Range<usize>) -> Range<usize>,
        mut record: impl FnMut(&Group, usize, Range<usize>),
    ) {
        let group = self.group;
        let hit = |pattern, span| {
            record(group, pattern, map(span));
            self.remaining -= 1;
            if self.remaining == 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let _ = group.distinct_literals(text, &mut self.seen, hit);
    }
}

impl Compiled {
    pub(crate) fn first(&self, text: &str, scratch: &mut Scratch) -> Option<Match> {
        let rules = self.general_rules();
        if text.len() >= super::frontier::MIN_INPUT
            && self.starts.is_some()
            && let Some(hit) = self.check_starts(text, scratch)
        {
            return Some(hit);
        }
        // Every proof spans at least one occurrence. The earliest occurrence
        // already wins if its first subscriber is unconditional. Equal spans
        // share one pattern and subscribers follow ascending rule ID order.
        if let Some(group) = self.direct_majority() {
            // The scalar trie can prove both endpoints before a later edit.
            // A projection barrier leaves the full proof plan in charge.
            let hit = if let Some(index) = group.normalized_index(text) {
                let Some(answer) = index.earliest(&group.index, text) else {
                    return self.first_proof(text, scratch);
                };
                answer?
            } else if group.search_pipeline(text) == Transform::NONE {
                group.index.earliest_pattern(text)?
            } else {
                return self.first_proof(text, scratch);
            };
            let (start, end) = (hit.start, hit.end);
            if let Some(id) = group.direct_hit(&self.facts, hit.pattern) {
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
                    // Every rule here has this sole positive fact. Nominees
                    // are linked in rule ID order, including duplicate uses.
                    let id = self.facts.nominees(segment.fact).next().unwrap();
                    ControlFlow::Break(Match {
                        id: rules[id].id(),
                        start: span.start,
                        end: span.end,
                    })
                })
                .break_value();
        }
        if let ControlFlow::Break(hit) = self.raw_threshold(text) {
            return hit;
        }
        let mut first = None;
        self.visit_proofs::<false>(text, scratch, |hit| {
            let key = |m: &Match| (m.start, m.end, m.id);
            if first.as_ref().is_none_or(|old| key(&hit) < key(old)) {
                first = Some(hit);
            }
        });
        first
    }

    pub(crate) fn all_positions(&self, text: &str, scratch: &mut Scratch, output: &mut Vec<Match>) {
        if let Some(group) = self.compact_literals(text)
            && self.compact_positions(group, text, scratch, output)
        {
            return;
        }
        self.visit_proofs::<true>(text, scratch, |hit| output.push(hit));
    }

    fn visit_proofs<const ALL: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        mut emit: impl FnMut(Match),
    ) {
        if text.len() < crate::search::MIN_BLOCK_BYTES
            && let [group] = self.groups.as_slice()
            && let Some(masks) = group.view_masks()
            && masks.direct_positions
            && self.emit_masked_positions(group, masks, text, &mut emit)
        {
            return;
        }
        // Joined and raw scans have no competing views. Keep the shared
        // projection setup and its buffers in the multi-view path.
        scratch.ranges.clear();
        let goal = if ALL { Goal::Positions } else { Goal::First };
        if matches!(
            self.joined_proofs(text, scratch, goal),
            ControlFlow::Continue(Coverage::Separate)
        ) {
            if let Some(group) = self.raw_expression() {
                let view = ScanView::Deferred(Cow::Borrowed(text));
                if self
                    .expression_positions(
                        group,
                        text,
                        Transform::NONE,
                        view,
                        scratch,
                        self.deferred_veto(text),
                    )
                    .is_break()
                {
                    return;
                }
            } else if !self.single_view_positions(text, scratch, goal) {
                self.visit_views::<ALL>(text, scratch, &mut emit);
            }
        }
        self.emit_positions(scratch, emit);
    }

    #[inline(never)]
    fn emit_masked_positions(
        &self,
        group: &Group,
        masks: &crate::compiler::RuleMasks,
        text: &str,
        mut emit: impl FnMut(Match),
    ) -> bool {
        const { assert!(crate::search::MIN_BLOCK_BYTES <= u16::MAX as usize) };
        let mut spans = [(0u16, 0u16); 64];
        let Some(proved) = masks.positions(group, text, &mut spans) else {
            return false;
        };
        let rules = self.general_rules();
        for id in super::evaluate::mask_rules(group, proved) {
            let rule = &rules[id];
            let mut start = u16::MAX;
            let mut end = 0;
            for &fact in &self.facts.conditions(rules, id)[..rule.positive] {
                start = start.min(spans[fact].0);
                end = end.max(spans[fact].1);
            }
            emit(Match {
                id: rule.id(),
                start: start as usize,
                end: end as usize,
            });
        }
        true
    }

    pub(super) fn emit_positions(&self, scratch: &Scratch, mut emit: impl FnMut(Match)) {
        let rules = self.general_rules();
        for (fact, initial) in scratch.ranges.iter() {
            let mut bounds = *initial;
            let result = match self.facts.position_check(fact) {
                PositionCheck::Skip => continue,
                PositionCheck::Emit(id) => Some(id),
                PositionCheck::Veto(id, v) => {
                    if scratch.ranges.get(v as usize).is_some() {
                        continue;
                    }
                    Some(id)
                }
                check @ (PositionCheck::Require(id, b) | PositionCheck::Both(id, b, _)) => {
                    let Some(other) = scratch.ranges.get(b as usize) else {
                        continue;
                    };
                    if let PositionCheck::Both(_, _, v) = check
                        && scratch.ranges.get(v as usize).is_some()
                    {
                        continue;
                    }
                    bounds.require(other);
                    Some(id)
                }
                PositionCheck::General => None,
            };
            if let Some(id) = result {
                emit(bounds.hit(id));
                continue;
            }
            // Several rules can share a nomination. Each must still
            // contribute its own earliest interval and rule ID.
            'candidate: for id in self.facts.nominees(fact) {
                let rule = &rules[id];
                let mut bounds = *initial;
                if rule.positive > 1 || rule.has_negative {
                    let (positive, veto) = self.facts.conditions(rules, id).split_at(rule.positive);
                    for &term in &positive[1..] {
                        let Some(proof) = scratch.ranges.get(term) else {
                            continue 'candidate;
                        };
                        bounds.require(proof);
                    }
                    if veto.iter().any(|&term| scratch.ranges.get(term).is_some()) {
                        continue;
                    }
                }
                emit(bounds.hit(rule.id()));
            }
        }
    }

    fn visit_views<const ALL: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch,
        mut emit: impl FnMut(Match),
    ) {
        let rules = self.general_rules();
        let mut literal = None;
        let stage = self.shared_prefixes.projection_stage(text);
        let mut prefix = None;
        let mask = self.shared_prefixes.source_mask(text);
        let rest = self.remaining_groups(text, mask, false, |group, covers| {
            let view = ScanView::Full(Projected::compact_normalized(
                group.pipeline,
                text,
                &mut scratch.projection,
                covers,
            ));
            if view.text().is_empty() {
                view.recycle(scratch);
            } else {
                let result =
                    self.expression_positions(group, text, group.pipeline, view, scratch, None);
                debug_assert!(result.is_continue());
            }
        });
        let mut groups = Self::active_groups(rest, text, mask).peekable();
        let mut first_group = true;
        while let Some(group) = groups.next() {
            // A pattern's first occurrence is final for all its subscribers
            // when no other view or alternative can supply an earlier span.
            // Test before a paired scan can consume the following group.
            let complete =
                ALL && first_group && group.single_posting_literals() && groups.peek().is_none();
            first_group = false;
            let mut record = |owner: &Group, pattern, span: Range<usize>| {
                for posting in owner.postings(pattern) {
                    if complete {
                        emit(Match {
                            id: posting.id,
                            start: span.start,
                            end: span.end,
                        });
                    } else {
                        scratch
                            .ranges
                            .entry_or_default(self.facts.literal(rules, posting.rule().0))
                            .add((span.start, span.end), span.end);
                    }
                }
            };
            if ALL && group.stream_positions(text, &mut groups, &mut scratch.patterns, &mut record)
            {
                continue;
            }
            if ALL
                && group.literal_only()
                && let Some((index, start)) = group.normalized_literal_scan(text)
            {
                let text = &text[start..];
                let mut record = |owner: &Group, pattern, span: Range<usize>| {
                    record(owner, pattern, start + span.start..start + span.end);
                };
                let mut positions = LiteralPositions::new(group, &mut scratch.patterns);
                let complete = group.scan_aligned(index, text, |pattern, span| {
                    if positions.seen.insert(pattern) {
                        record(group, pattern, span);
                        positions.remaining -= 1;
                        if positions.remaining == 0 {
                            return ControlFlow::Break(());
                        }
                    }
                    ControlFlow::Continue(())
                });
                if !complete {
                    // Keep the bitmap so a crossing match can be found without
                    // delivering any already-settled pattern a second time.
                    let view = group.pipeline.projected_with(text, &mut scratch.projection);
                    positions.scan(&view.text, |span| view.original(span), &mut record);
                    view.recycle(&mut scratch.projection);
                }
                continue;
            }
            // Shared stages and tiled inputs already own their projection.
            let folded =
                group.ascii_folded && text.len() <= crate::views::CACHE_BYTES && stage.is_none();
            let pipeline = if folded {
                group.pipeline
            } else {
                group.pipeline_for(text, mask)
            };
            let pipeline = mask.map_or(pipeline, |m| pipeline.active_suffix(m));
            if ALL
                && group.literal_only()
                && tiles::collect(
                    group,
                    pipeline,
                    text,
                    &mut scratch.projection,
                    &mut scratch.patterns,
                    &mut record,
                )
            {
                continue;
            }
            let expression = group.local_anchors().is_none() && !group.literal_only();
            let view = if folded {
                ScanView::Full(Projected::folded(text, &mut scratch.projection))
            } else if expression
                && text.len() <= 64
                && matches!(pipeline, Transform::ROMANIZE_COMPACT | Transform::DELETE)
            {
                ScanView::Deferred(pipeline.apply_with(text, &mut scratch.projection.text))
            } else if expression
                && let Some((flat, indices)) = scratch.projection.compact_offsets(pipeline, text)
            {
                ScanView::Packed(flat, indices)
            } else if let Some(first) = stage
                && pipeline.shareable_first_stage() == Some(first)
            {
                // Filters and streaming groups may bypass projection entirely.
                let base = prefix.get_or_insert_with(|| first.projected(text));
                base.then(pipeline.without(first), &mut scratch.projection)
                    .map_or(ScanView::Shared(base), ScanView::Full)
            } else {
                ScanView::Full(pipeline.projected_with(text, &mut scratch.projection))
            };
            if view.text().is_empty() {
                view.recycle(scratch);
                continue;
            }
            if let Some(plan) = group.local_anchors() {
                // A local anchor cannot have a competing proof or a veto
                // in another view. Emit it without a per-rule result slot.
                self.scan_anchor_positions::<ALL>(
                    group,
                    plan,
                    view.projected(),
                    scratch,
                    &mut emit,
                );
                view.recycle(scratch);
                continue;
            }
            if group.literal_only() {
                let projected = view.projected();
                if ALL {
                    LiteralPositions::new(group, &mut scratch.patterns).scan(
                        &projected.text,
                        |span| projected.original(span),
                        record,
                    );
                } else {
                    super::literals::visit_first_literal(group, projected, &mut literal);
                }
                view.recycle(scratch);
                continue;
            }
            let result = self.expression_positions(group, text, pipeline, view, scratch, None);
            debug_assert!(result.is_continue());
        }
        if let Some((range, id)) = literal {
            emit(Match {
                id: rules[id].id(),
                start: range.start,
                end: range.end,
            });
        }
    }

    fn expression_positions(
        &self,
        group: &Group,
        text: &str,
        pipeline: Transform,
        view: ScanView<'_, '_>,
        scratch: &mut Scratch,
        veto: Option<&str>,
    ) -> ControlFlow<()> {
        // The proof horizon is valid for end-ordered hits only.
        let direct = veto.is_some()
            || (self.direct_proofs()
                && !matches!(group.index, crate::search::Index::Prefix(_))
                && group.independent_starts(view.text()).is_none());
        let mut resolve = pipeline.source_ranges(text);
        let scan = group.independent_evidence(
            view.text(),
            direct,
            scratch.position_hits(group, view.text(), direct, veto.is_some(), |span| {
                view.original(span, &mut resolve)
            }),
        );
        view.recycle(scratch);
        if let ControlFlow::Break(pending) = scan
            && let Some(needle) = veto
        {
            // Only a single raw, unguarded veto can be deferred. A negative
            // hit settles it. At the positive horizon every earlier end has
            // been checked, but a veto may still end at this same byte.
            let Some(end) = pending else {
                return ControlFlow::Break(());
            };
            let start = text.floor_char_boundary(end.saturating_sub(needle.len()));
            if super::contains_veto(&text[start..], needle) {
                return ControlFlow::Break(());
            }
        }
        scratch.finish_positions();
        ControlFlow::Continue(())
    }
}

impl Scratch {
    // Shared by a single view and a source-aligned raw batch row.
    // The per-view position state also tells us when a spelling is done.
    pub(super) fn position_hits<'a>(
        &'a mut self,
        group: &'a Group,
        view: &'a str,
        direct: bool,
        veto: bool,
        mut original: impl FnMut(Range<usize>) -> Range<usize> + 'a,
    ) -> impl FnMut(usize, Range<usize>) -> ControlFlow<Option<usize>> + 'a {
        self.positions.clear();
        let mut remaining = group.distinct_conditions - usize::from(veto);
        self.patterns.begin(0);
        let mut stop_at = usize::MAX;
        move |pattern, span| {
            if span.end >= stop_at {
                return ControlFlow::Break(Some(span.end));
            }
            // A fixed term's later occurrences cannot start earlier.
            // Other alternatives can still improve an already met bound.
            if self.patterns.contains(pattern) {
                return ControlFlow::Continue(());
            }
            // Only retire this spelling after one occurrence passes all
            // guards. Subscribers can reach their thresholds on different
            // hits, and other spellings can still improve the first span.
            let mut pending = group.targets[pattern].len();
            // All accepted conditions for this hit have the same source span.
            let mut source = None;
            group.dispatch(view, pattern, &span, |segment| {
                if veto && segment.negative {
                    return ControlFlow::Break(None);
                }
                let source = source.get_or_insert_with(|| original(span.clone()));
                let progress = self.record_position(segment, source);
                if progress != Progress::Pending {
                    pending -= 1;
                }
                if direct && progress == Progress::Reached {
                    remaining -= 1;
                    if remaining == 0 {
                        stop_at = span.end.saturating_add(group.index.max_pattern_len());
                    }
                }
                ControlFlow::Continue(())
            })?;
            if pending == 0 {
                self.patterns.mark_growing(pattern);
            }
            ControlFlow::Continue(())
        }
    }

    pub(super) fn record_position(
        &mut self,
        segment: &Evidence,
        source: &Range<usize>,
    ) -> Progress {
        // At threshold one each occurrence is a complete
        // interval. Counts above one cannot span views.
        if segment.threshold == 1 {
            let bound = self.ranges.entry_or_default(segment.fact);
            let first = bound.end == usize::MAX;
            bound.add((source.start, source.end), source.end);
            if first {
                Progress::Reached
            } else {
                Progress::Settled
            }
        } else {
            self.positions
                .entry_or_default(segment.fact)
                .record((source.start, source.end), segment.threshold)
        }
    }

    pub(super) fn finish_positions(&mut self) {
        for (fact, proof) in self.positions.drain() {
            let Some(end) = proof.required_end() else {
                continue;
            };
            let anchor = (proof.first.0, proof.first.1.max(end));
            self.ranges.entry_or_default(fact).add(anchor, end);
        }
    }
}

// The earliest complete interval and earliest completion can belong to
// different views. Only the former may supply a conjunction's start.
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    anchor: (usize, usize),
    end: usize,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            anchor: (usize::MAX, usize::MAX),
            end: usize::MAX,
        }
    }
}

impl Bounds {
    // A conjunction needs every condition to finish. In contrast, any
    // single view below can provide the earliest finish for a fact.
    fn require(&mut self, other: &Self) {
        self.anchor = self.anchor.min(other.anchor);
        self.end = self.end.max(other.end);
    }

    fn hit(self, id: crate::RuleId) -> Match {
        Match {
            id,
            start: self.anchor.0,
            end: self.anchor.1.max(self.end),
        }
    }

    pub(super) fn add(&mut self, anchor: (usize, usize), end: usize) {
        self.anchor = self.anchor.min(anchor);
        self.end = self.end.min(end);
    }
}

// Each counted condition receives nondecreasing view ends. Projection
// preserves that order even when it maps several ends to one scalar.
// Keep the earliest interval independently of the threshold witness.
#[derive(Default)]
pub(super) struct SegmentPosition {
    pub(super) first: (usize, usize),
    count: u32,
    threshold: u32,
    end: usize,
}

impl SegmentPosition {
    pub(super) fn record(&mut self, interval: (usize, usize), threshold: u32) -> Progress {
        self.threshold = threshold;
        if self.count == 0 || interval < self.first {
            self.first = interval;
        }
        let progress = Progress::advance(&mut self.count, threshold);
        if progress == Progress::Reached {
            self.end = interval.1;
        }
        progress
    }

    pub(super) fn required_end(&self) -> Option<usize> {
        (self.count != 0 && self.count == self.threshold).then_some(self.end)
    }
}
