mod tiles;

use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use super::{Scratch, scratch::Progress, stream::Goal};
use crate::{
    Match,
    compiler::{Compiled, Evidence, Group, PositionCheck, Scope},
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

// A shared prefix must support later transformations. A final expression
// view only needs to resolve the two endpoints of a nonempty match.
enum PositionView<'a, 'b> {
    Shared(&'b Projected<'a>),
    Full(Projected<'a>),
    Deferred(Cow<'a, str>),
    Packed(String, Vec<u16>),
}

impl PositionView<'_, '_> {
    fn compact<'a>(
        pipeline: Transform,
        source: &'a str,
        scratch: &mut Scratch,
        positions: bool,
        covers: &mut bool,
    ) -> PositionView<'a, 'a> {
        if let Some((flat, offsets)) = scratch.projection.compact_offsets(pipeline, source) {
            PositionView::Packed(flat, offsets)
        } else if positions {
            PositionView::Full(Projected::compact_normalized(
                pipeline,
                source,
                &mut scratch.projection,
                covers,
            ))
        } else {
            PositionView::Deferred(pipeline.compact_with_gaps(
                source,
                &mut scratch.projection.text,
                covers,
                |gap| scratch.gaps.insert(gap),
            ))
        }
    }

    fn gap_test<'a>(
        &'a self,
        gaps: &'a super::scratch::Gaps,
    ) -> impl FnMut(&Range<usize>) -> bool + 'a {
        let mut projected_gaps = match self {
            PositionView::Full(p) => Some(p.gap_test()),
            _ => None,
        };
        let mut id_gaps = gaps.gap_test();
        move |span: &Range<usize>| match self {
            PositionView::Packed(_, offsets) => {
                usize::from(offsets[span.end - 1] - offsets[span.start]) + 1 != span.len()
            }
            PositionView::Deferred(_) => id_gaps(span),
            _ => projected_gaps.as_mut().is_some_and(|test| test(span)),
        }
    }

    fn text(&self) -> &str {
        match self {
            Self::Packed(text, _) => text,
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
            Self::Packed(_, offsets) => {
                usize::from(offsets[span.start])..usize::from(offsets[span.end - 1]) + 1
            }
            Self::Deferred(Cow::Borrowed(_)) => span,
            Self::Deferred(Cow::Owned(_)) => map(span),
            Self::Full(view) => view.original(span),
            Self::Shared(view) => view.original(span),
        }
    }

    // Resume at the source scalar supplying the last M-1 retained bytes.
    // Include an entire expansion if the cut falls inside it.
    fn overlap_start(&self, width: usize, source_len: usize) -> usize {
        let flat = self.text();
        if flat.is_empty() || width == 1 {
            return source_len;
        }
        let at = flat.floor_char_boundary(flat.len().saturating_sub(width - 1));
        self.original(at..flat.len(), &mut |_| unreachable!()).start
    }

    fn projected(&self) -> &Projected<'_> {
        match self {
            Self::Shared(view) => view,
            Self::Full(view) => view,
            Self::Packed(..) | Self::Deferred(_) => unreachable!(),
        }
    }

    fn recycle(self, scratch: &mut Scratch) {
        match self {
            Self::Packed(flat, indices) => scratch.projection.recycle_offsets(flat, indices),
            Self::Deferred(text) => scratch.projection.text.recycle(text),
            Self::Full(view) => view.recycle(&mut scratch.projection),
            Self::Shared(_) => {}
        }
    }
}

const WITNESS_PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
const WITNESS_PROBE: usize = 4 * WITNESS_PREFIX;

impl Compiled {
    // Every rule needs its final veto state. Use the packed proof once,
    // either immediately or after a cheaper raw mask failed. Two local
    // masks can settle both scopes independently.
    pub(super) fn packed_witness(
        &self,
        group: &Group,
        text: &str,
        after_raw: bool,
    ) -> Option<ControlFlow<usize>> {
        if group.early_witness {
            return None;
        }
        let dense = self.facts.masks.as_ref()?.dense.as_ref()?;
        // One scalar witness window is already a single scan. Use
        // packed labels for larger inputs until the byte path takes over.
        let labels = group.normalized.is_some() && text.len() < crate::search::MIN_BLOCK_BYTES;
        if labels && text.len() < 2 * WITNESS_PREFIX {
            return None;
        }
        let defer = match self.groups.as_slice() {
            [raw, normalized]
                if !labels && text.len() > WITNESS_PREFIX && raw.local_masks().is_some() =>
            {
                if normalized.local_masks().is_some() {
                    return None;
                }
                true
            }
            _ => false,
        };
        if defer != after_raw {
            return None;
        }
        dense.scan(group, text).map(super::evaluate::dense_witness)
    }

    // Compact hits that cross a deletion can retire only DELETE subscribers.
    // A later contiguous hit may still be the first proof for the same key.
    fn compact_positions(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        output: &mut Vec<Match>,
    ) -> bool {
        let pipeline = crate::views::ASCII_STAGES;
        let mut covers = true;
        let view = PositionView::compact(pipeline, text, scratch, true, &mut covers);
        // A deleted expansion such as ™ → tm can hide an earlier
        // ordinary hit. Decide coverage before publishing any result.
        if covers {
            let mut crosses = view.gap_test(&scratch.gaps);
            let rules = self.general_rules();
            let mut remaining = rules.len();
            scratch.patterns.begin(0);
            let _ = group.index.group_hits(view.text(), |pattern, span| {
                let scopes = scratch.patterns.mark_scopes(pattern, crosses(&span));
                if scopes == 0 {
                    return ControlFlow::Continue(());
                }
                let mut source = None;
                for id in group.pattern_rules(pattern) {
                    let rule = &rules[id.0];
                    if scopes & (1 << u32::from(rule.allows_deletions())) != 0 {
                        let range = source.get_or_insert_with(|| {
                            view.original(span.clone(), &mut |_| unreachable!())
                        });
                        output.push(Match {
                            id: rule.id(),
                            start: range.start,
                            end: range.end,
                        });
                        remaining -= 1;
                        if remaining == 0 {
                            return ControlFlow::Break(());
                        }
                    }
                }
                ControlFlow::Continue(())
            });
        }
        view.recycle(scratch);
        scratch.gaps.clear();
        covers
    }

    #[inline(always)]
    pub(super) fn joined_proofs(
        &self,
        text: &str,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize, bool> {
        if let Some(group) = self.joint_fold().or_else(|| self.combined_index()) {
            // Neither scope can satisfy a mandatory non-ASCII segment.
            if group.requires_non_ascii && text.is_ascii() {
                return ControlFlow::Continue(true);
            }
            if matches!(goal, Goal::Witness) {
                // A separate raw index can settle a witness in one pass.
                // Preserve it for short stable byte scans, where checking
                // every folded spelling can cost more than a second pass.
                let separate = group.raw_words.is_empty() && self.combined_index().is_some();
                // On full blocks a joined scan can retire every rule
                // on vetoes. Avoid a speculative normalization walk if
                // the raw index could settle the query on its own.
                if !group.early_witness
                    && (!separate
                        || !group.ascii_folded
                        || (text.len() >= crate::search::MIN_BLOCK_BYTES && text.is_ascii()))
                    && let Some(proved) = group.tagged_proof(text, true)
                {
                    return match super::evaluate::mask_rules(group, proved).next() {
                        Some(id) => ControlFlow::Break(id),
                        None => ControlFlow::Continue(true),
                    };
                }
                if let Some(result) = self.packed_witness(group, text, false) {
                    return result.map_continue(|()| true);
                }
                // In a single witness window stable scalar labels can
                // settle both scopes without a second normalization pass.
                if separate && (group.normalized.is_none() || text.len() >= 2 * WITNESS_PREFIX) {
                    return ControlFlow::Continue(false);
                }
            }
            // Keep the separate raw witness plan on larger remapped inputs.
            // A failed source attempt can repeat at most one bounded probe.
            if matches!(goal, Goal::Witness)
                && group.source_witness
                && text.len() <= WITNESS_PROBE
                && (group.raw_words.is_empty() || text.len() <= WITNESS_PREFIX)
            {
                self.source_witness(group, text, scratch)?;
                if group.fold_preserves_spans(text) {
                    return ControlFlow::Continue(true);
                }
                // An edit may have supplied a missing term or a veto. Start
                // again in the projected view with no speculative nominees.
                scratch.ids.clear();
            }
            // Counted byte-DFA scans can retire repeated spellings once
            // the input reaches the full evidence block size. Keep all
            // witness shortcuts and independent start scans unchanged.
            let retire = |goal| {
                !matches!(goal, Goal::Witness)
                    && (text.len() >= crate::search::MIN_BLOCK_BYTES
                        || (text.len() >= crate::search::MIN_EVIDENCE_BYTES
                            && !group.uncounted
                            && group.quads.is_none()
                            && group.index.dfa().is_some()))
            };
            let positions = matches!(goal, Goal::First | Goal::Positions);
            if positions && self.aligned_positions(group, text, scratch, goal) {
                return ControlFlow::Continue(true);
            }
            if !group.raw_words.is_empty() {
                // With scalar labels we can search both sets of keys
                // immediately. Bound any projection after an unaligned
                // edit to the same budget as a whole-input case check.
                if matches!(goal, Goal::Witness)
                    && text.len() > WITNESS_PREFIX
                    && (group.normalized.is_none() || text.len() > WITNESS_PROBE)
                {
                    return ControlFlow::Continue(false);
                }
                if retire(goal) {
                    return self.scan_folded::<true, true>(group, text, scratch, goal);
                }
                return self.scan_folded::<false, true>(group, text, scratch, goal);
            }
            // With a veto on every rule we need all the evidence, even
            // when the caller needs only one matching ID.
            let goal = match goal {
                Goal::Witness if !group.early_witness => Goal::Ids,
                other => other,
            };
            if matches!(goal, Goal::Witness)
                && group.presence_only()
                && group.ascii_folded
                && crate::views::NORMALIZE_NONEMPTY
                && group.index.max_pattern_len() <= crate::search::MAX_OVERLAP_PATTERN
            {
                return self.folded_presence(group, text, scratch);
            }
            if retire(goal) {
                return self.scan_folded::<true, false>(group, text, scratch, goal);
            }
            // Limit whole-input probes before a possible early witness.
            // Longer witnesses keep the progressively growing windows.
            if !positions
                && group.ascii_folded
                && group.uncounted
                && (!matches!(goal, Goal::Witness) || text.len() <= WITNESS_PROBE)
                && group.fold_preserves_spans(text)
            {
                group.independent_evidence(
                    text,
                    matches!(goal, Goal::Witness),
                    self.aligned_hits::<false>(group, text, scratch, goal),
                )?;
                return ControlFlow::Continue(true);
            }
            return self.scan_folded::<false, false>(group, text, scratch, goal);
        }
        // A normalized expression view can settle a short row in the
        // same scalar pass as positions. Beyond one witness window keep
        // the selective byte scanner for IDs and existence.
        if text.len() <= WITNESS_PREFIX
            && matches!(goal, Goal::Ids | Goal::Witness)
            && let [group] = self.groups.as_slice()
            && !group.targets.is_empty()
            && group.local_anchors().is_none()
            && group.normalized_index(text).is_some()
        {
            if group.presence_only() || !group.limits.is_empty() {
                return self.scan_folded::<true, false>(group, text, scratch, goal);
            }
            return self.scan_folded::<false, false>(group, text, scratch, goal);
        }
        if matches!(goal, Goal::Witness) {
            if text.len() < crate::search::MIN_BLOCK_BYTES
                && let Some(group) = self.witness_index(text)
            {
                return self.joined_views::<true>(group, text, scratch, goal);
            }
        } else if let Some(group) = self.joined_index(text) {
            return self.joined_views::<false>(group, text, scratch, goal);
        }
        ControlFlow::Continue(false)
    }

    // Each stable folded occurrence survives in the true normalized input.
    // Replacements are nonempty, so separate source occurrences stay distinct.
    // The adjacent scalars supply the exact transformed guard classes. Only
    // a complete positive proof can break before we check for hidden edits.
    #[inline(never)]
    fn source_witness(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
    ) -> ControlFlow<usize> {
        use crate::syntax::{UNCONDITIONAL, boundary};
        scratch.begin_terms(0);
        group.independent_evidence(text, true, |pattern, span| {
            for target in &*group.targets[pattern] {
                if target.scope == Scope::Raw {
                    let changed = match group.raw_words.get(pattern) {
                        Some(Some(raw)) => &text[span.clone()] != raw.as_ref(),
                        _ => text.as_bytes()[span.clone()]
                            .iter()
                            .any(u8::is_ascii_uppercase),
                    };
                    if changed
                        || (target.guard != UNCONDITIONAL
                            && target.guard & boundary::class(text, &span) == 0)
                    {
                        continue;
                    }
                } else if target.guard != UNCONDITIONAL
                    && target.guard & boundary::normalized_class(text, &span) == 0
                {
                    continue;
                }
                if let Some(id) = target.direct_hit(&self.facts) {
                    return ControlFlow::Break(id.0);
                }
                if target.threshold == 1 || scratch.count(target.fact, target.threshold) {
                    scratch.ids.notify(self, target.fact, true)?;
                }
            }
            ControlFlow::Continue(())
        })
    }

    fn aligned_positions(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> bool {
        let aligned = group.ascii_folded
            && text.len() < crate::search::MIN_BLOCK_BYTES
            && (!matches!(goal, Goal::First)
                || self.facts.pending.is_empty()
                || (group.uncounted && group.raw_words.is_empty()));
        if !aligned || !group.fold_preserves_spans(text) {
            return false;
        }
        scratch.positions.clear();
        let _ = group.independent_evidence(
            text,
            false,
            self.aligned_hits::<true>(group, text, scratch, goal),
        );
        scratch.finish_positions();
        true
    }

    // Folding ASCII case preserves the byte offsets and word boundaries
    // of an aligned view. A fixed spelling can be skipped only once every
    // subscriber has accepted a complete proof, including raw spellings.
    pub(super) fn aligned_hits<'a, const POS: bool>(
        &'a self,
        group: &'a Group,
        text: &'a str,
        scratch: &'a mut Scratch,
        goal: Goal,
    ) -> impl FnMut(usize, Range<usize>) -> ControlFlow<usize> + 'a {
        let mut delivered = 0u64;
        move |pattern, span| {
            let bit = if pattern < 64 { 1u64 << pattern } else { 0 };
            if POS && delivered & bit != 0 {
                return ControlFlow::Continue(());
            }
            let mut raw = None;
            let mut pending = group.targets[pattern].len();
            group.dispatch(text, pattern, &span, |target| {
                if group.ascii_folded
                    && target.scope == Scope::Raw
                    && !*raw.get_or_insert_with(|| match group.raw_words.get(pattern) {
                        Some(Some(word)) => &text[span.clone()] == word.as_ref(),
                        _ => !text.as_bytes()[span.clone()]
                            .iter()
                            .any(u8::is_ascii_uppercase),
                    })
                {
                    return ControlFlow::Continue(());
                }
                if POS {
                    let progress = scratch.record_position(target, &span);
                    if progress != Progress::Pending {
                        pending -= 1;
                    }
                } else if target.threshold == 1 || scratch.count(target.fact, target.threshold) {
                    scratch
                        .ids
                        .joined(self, target.fact, goal, matches!(goal, Goal::Witness))?;
                }
                ControlFlow::Continue(())
            })?;
            if POS && pending == 0 {
                delivered |= bit;
            }
            ControlFlow::Continue(())
        }
    }

    // Before a non-ASCII normalization key the folded DFA sees all
    // matches. Unguarded presence has no counts or source offsets to
    // preserve, so an overlap can repeat a fact without changing its proof.
    #[inline(never)]
    fn folded_presence(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
    ) -> ControlFlow<usize, bool> {
        // Bound the work before the first possible early return.
        let probe = &text[..text.floor_char_boundary(4 * crate::search::MAX_OVERLAP_PATTERN)];
        let clear = crate::views::folded_parts(probe).map_or(probe, |(prefix, _)| prefix);
        if !clear.is_empty() {
            group.independent_evidence(clear, true, |pattern, span| {
                for target in &*group.targets[pattern] {
                    if target.scope != Scope::Raw
                        || !clear.as_bytes()[span.clone()]
                            .iter()
                            .any(u8::is_ascii_uppercase)
                    {
                        scratch.ids.notify(self, target.fact, true)?;
                    }
                }
                ControlFlow::Continue(())
            })?;
        }
        if clear.len() == text.len() {
            return ControlFlow::Continue(true);
        }
        let overlap = group.index.max_pattern_len() - 1;
        let resume = clear.floor_char_boundary(clear.len().saturating_sub(overlap));
        self.scan_folded::<false, false>(group, &text[resume..], scratch, Goal::Witness)
    }

    #[inline(never)]
    fn scan_normalized<const RETIRE: bool>(
        &self,
        index: &crate::search::Normalized,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize, Option<usize>> {
        use crate::syntax::{UNCONDITIONAL, boundary};
        let positions = matches!(goal, Goal::First | Goal::Positions);
        let witness = matches!(goal, Goal::Witness);
        index.scan(&group.index, text, |pattern, span| {
            if RETIRE && scratch.patterns.contains(pattern) {
                return ControlFlow::Continue(());
            }
            // As in the projected tail, every subscriber must prove its
            // own spelling, boundary and threshold on this occurrence.
            let mut complete = RETIRE;
            for target in &*group.targets[pattern] {
                if target.scope == Scope::Raw {
                    // With stable labels every participating scalar is
                    // unchanged. Only remapped keys need a source check.
                    if (!group.raw_words.is_empty()
                        && group.raw_words[pattern].as_deref() != Some(&text[span.clone()]))
                        || (target.guard != UNCONDITIONAL
                            && target.guard & boundary::class(text, &span) == 0)
                    {
                        complete = false;
                        continue;
                    }
                } else if target.guard != UNCONDITIONAL
                    && target.guard & boundary::normalized_class(text, &span) == 0
                {
                    complete = false;
                    continue;
                }
                if positions {
                    let progress = scratch.record_position(target, &span);
                    complete &= progress != Progress::Pending;
                } else {
                    complete &= scratch.joined_id(self, target, goal, witness)?;
                }
            }
            if complete {
                scratch.patterns.mark_growing(pattern);
            }
            ControlFlow::Continue(())
        })
    }

    // Scalar folds concatenate replacements. Every raw hit therefore
    // survives in the transformed input. Verify its bytes and any boundaries
    // in the source to reject extra hits created by folds and deletions.
    #[inline(never)]
    fn scan_folded<const RETIRE: bool, const REMAPPED: bool>(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize, bool> {
        use crate::syntax::{UNCONDITIONAL, boundary};
        let positions = matches!(goal, Goal::First | Goal::Positions);
        let witness = !RETIRE && matches!(goal, Goal::Witness);
        // Grow witness windows until a positive rule settles. A possible
        // veto still requires evidence from the entire document.
        let mut prefix = !REMAPPED && witness && text.len() >= 2 * WITNESS_PREFIX;
        let mut size = WITNESS_PREFIX;
        let mut tail = text;
        let mut consumed = 0;
        scratch.positions.clear();
        scratch.begin_terms(0);
        let mut source_base = 0;
        if RETIRE {
            // Stable labels and the projected tail share pattern ordinals.
            scratch.patterns.begin(0);
        }
        // Keep the interleaved byte DFA for complete blocks.
        if !prefix
            && let Some(index) = &group.normalized
            && (witness
                || text.len() < crate::search::MIN_EVIDENCE_BYTES
                || group.index.dfa().is_none())
        {
            // A miss on the original starts rules out the stable terms
            // only if normalization cannot create an occurrence either.
            if !REMAPPED && group.index.scalar_start(text).is_none() {
                let bits = group.normalization_check.unwrap_or(group.pipeline.bits());
                if bits == 0 || !crate::views::may_change(text, bits) {
                    return ControlFlow::Continue(true);
                }
            }
            let cut = if RETIRE && !REMAPPED {
                self.scan_normalized::<true>(index, group, text, scratch, goal)?
            } else {
                self.scan_normalized::<false>(index, group, text, scratch, goal)?
            };
            let Some(cut) = cut else {
                scratch.finish_positions();
                return ControlFlow::Continue(true);
            };
            // Every participating symbol before the cut preserves its
            // width. Keep one spelling and its left neighbor to recover
            // the state. Suppress hits wholly owned by the prefix.
            let keep = group.index.max_pattern_len().saturating_add(4);
            source_base = text.floor_char_boundary(cut.saturating_sub(keep));
            tail = &text[source_base..];
            consumed = cut - source_base;
        }
        loop {
            let input = if prefix {
                &tail[..tail.floor_char_boundary(size)]
            } else {
                tail
            };
            // The folded DFA maps ASCII case in its byte classes. This
            // preserves all boundaries and offsets when no other edit is needed.
            let view = if group.separators_inert
                && input.len() >= crate::search::MIN_EVIDENCE_BYTES
                && !input.is_ascii()
                && !crate::views::may_change(input, crate::views::NON_SEPARATOR_FOLD)
            {
                // Both the original scalar and its replacement interrupt
                // every key. Keeping it retains source offsets for raw hits.
                if group.ascii_folded {
                    Transform::NONE.projected_with(input, &mut scratch.projection)
                } else {
                    Projected::ascii_lowercase(input, &mut scratch.projection)
                }
            } else if group.ascii_folded {
                Projected::folded(input, &mut scratch.projection)
            } else if !REMAPPED
                && let crate::search::Index::Prefix(prefix) = &group.index
                && let Some(impact) = &prefix.impact
                && impact.clear(input)
            {
                // No edited scalar can supply part of a key, and only
                // raw guards can observe changes outside a key.
                Transform::NONE.projected_with(input, &mut scratch.projection)
            } else if group.pipeline == Transform::NORMALIZE
                && input.len() >= 128
                && !input.is_ascii()
                && let Some(view) =
                    Projected::aligned(input, group.normalization_check, &mut scratch.projection)
            {
                view
            } else {
                let pipeline = if !input.is_ascii()
                    && !crate::views::may_change(
                        input,
                        group.normalization_check.unwrap_or(group.pipeline.bits()),
                    ) {
                    Transform::NONE
                } else {
                    group.pipeline
                };
                pipeline.projected_with(input, &mut scratch.projection)
            };
            // In an exact borrowed view, an unguarded occurrence already
            // proves every subscriber. No source coordinates are needed.
            if !REMAPPED
                && matches!(goal, Goal::MaskedIds)
                && group.independent_starts(input).is_none()
                && !group.ascii_folded
                && group.presence_only()
                && matches!(view.text, Cow::Borrowed(_))
            {
                group.index.group_ids(input, false, |pattern| {
                    for target in &*group.targets[pattern] {
                        scratch.ids.mask_fact(self, target.fact);
                    }
                    ControlFlow::Continue(())
                })?;
                return ControlFlow::Continue(true);
            }
            let mut record =
                |pattern: usize,
                 span: Range<usize>,
                 mut watch: Option<&mut super::frontier::Watch<'_>>| {
                    if RETIRE && scratch.patterns.contains(pattern) {
                        return ControlFlow::Continue(());
                    }
                    let source = view.original(span.clone());
                    // Defer the last source scalar of each window until the
                    // right neighbor is available. Count every expansion once.
                    if source.end <= consumed || (prefix && source.end == input.len()) {
                        return ControlFlow::Continue(());
                    }
                    // This fixed spelling cannot improve either endpoint on a later
                    // visit. Other alternatives remain live. Every subscriber must
                    // pass in its own scope before we can retire the spelling.
                    let mut complete = RETIRE;
                    for target in &*group.targets[pattern] {
                        let (haystack, range) = if target.scope == Scope::Raw {
                            // A matching raw spelling normalizes to the entire
                            // key. A partial expansion would produce more bytes.
                            let changed = if REMAPPED && let Some(raw) = &group.raw_words[pattern] {
                                input[source.clone()] != **raw
                            } else if matches!(view.text, Cow::Owned(_)) {
                                input[source.clone()] != view.text[span.clone()]
                            } else {
                                group.ascii_folded
                                    && input.as_bytes()[source.clone()]
                                        .iter()
                                        .any(u8::is_ascii_uppercase)
                            };
                            if changed {
                                complete = false;
                                continue;
                            }
                            (input, &source)
                        } else {
                            (&*view.text, &span)
                        };
                        // A right boundary at the cut is not conclusive.
                        if target.guard != UNCONDITIONAL
                            && ((prefix && range.end == haystack.len())
                                || target.guard & boundary::class(haystack, range) == 0)
                        {
                            complete = false;
                            continue;
                        }
                        // Only a new crossing updates the frontier. A previous
                        // crossing still permits this spelling to retire.
                        if positions {
                            let progress = scratch.record_position(
                                target,
                                &(source.start + source_base..source.end + source_base),
                            );
                            if let Some(watch) = &mut watch {
                                watch.observe(
                                    target.fact,
                                    source.start,
                                    progress == Progress::Reached,
                                );
                            }
                            complete &= progress != Progress::Pending;
                        } else {
                            complete &= scratch.joined_id(self, target, goal, witness)?;
                        }
                    }
                    if complete {
                        scratch.patterns.mark_growing(pattern);
                    }
                    ControlFlow::Continue(())
                };
            let found = if matches!(goal, Goal::First)
                && consumed == 0
                && source_base == 0
                && !self.facts.pending.is_empty()
            {
                super::frontier::watch_first(group, &view, &self.facts.pending, record);
                ControlFlow::Continue(())
            } else {
                group.independent_evidence(&view.text, witness, |p, span| record(p, span, None))
            };
            let identity = view.has_identity_offsets();
            view.recycle(&mut scratch.projection);
            found?;
            if !prefix {
                break;
            }
            // A rule's nominating fact may arrive before its other terms.
            // Recheck completed conjunctions here. A later veto could still
            // invalidate any rule with a negative condition.
            let rules = self.general_rules();
            if let Some(id) = scratch
                .ids
                .matching_indices(self)
                .find(|&id| !rules[id].has_negative)
            {
                return ControlFlow::Break(id);
            }
            let width = group.index.max_pattern_len();
            if group.pipeline == Transform::NORMALIZE
                && crate::views::NORMALIZE_NONEMPTY
                && width <= crate::search::MAX_OVERLAP_PATTERN
            {
                // Retain a crossing pattern and one left neighbor. Each
                // normalized byte consumes at most one UTF-8 scalar.
                let keep = (if identity { width } else { 4 * width }) + 4;
                let skip = input.floor_char_boundary(input.len().saturating_sub(keep));
                tail = &tail[skip..];
                consumed = input.len() - skip - 1;
                size = size.saturating_mul(2);
                prefix = tail.len() > size;
            } else {
                // Deletions may bridge an unbounded gap in the source.
                scratch.ids.clear();
                scratch.begin_terms(0);
                prefix = false;
            }
        }
        scratch.finish_positions();
        ControlFlow::Continue(true)
    }

    #[inline(never)]
    fn joined_views<const WITNESS: bool>(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        mut goal: Goal,
    ) -> ControlFlow<usize, bool> {
        let positions = matches!(goal, Goal::First | Goal::Positions);
        // A short prefix gives witnesses a chance to finish before
        // projecting the entire input. Overlap is safe for presence-only
        // facts, including vetoes. Long queries keep their block plans.
        const PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
        let width = group.index.max_pattern_len();
        let split = WITNESS && text.len() > PREFIX && width <= crate::search::MAX_OVERLAP_PATTERN;
        // A merged group has no pipeline. A pair must retain all of its
        // folds, including when a deleted expansion forces an ordinary scan.
        let pipeline = group.pipeline | crate::views::ASCII_STAGES;
        let mut covers = true;
        let mut input = text;
        let mut head = split;
        loop {
            let source = if head {
                &input[..input.floor_char_boundary(PREFIX)]
            } else {
                input
            };
            let compact = if WITNESS && !head && group.pipeline.contains(Transform::DELETE) {
                // All rules have a compact view. No subscriber needs cuts.
                PositionView::Deferred(if source.is_ascii() {
                    pipeline.apply_with(source, &mut scratch.projection.text)
                } else {
                    pipeline.compact_text(source, &mut scratch.projection.text, &mut covers)
                })
            } else {
                PositionView::compact(pipeline, source, scratch, positions || head, &mut covers)
            };
            // A remaining ordinary scan may supply an earlier proof.
            if positions && !covers {
                goal = Goal::Positions;
            }
            let result = self.scan_joined::<WITNESS>(group, &compact, scratch, goal);
            let next =
                (head && result.is_continue()).then(|| compact.overlap_start(width, source.len()));
            compact.recycle(scratch);
            scratch.gaps.clear();
            result?;
            let Some(skip) = next else { break };
            input = &text[skip..];
            head = false;
        }
        // A deletion such as ™ → tm can supply earlier or unique evidence
        // in the ordinary view. Retain the compact facts and add only the
        // missing view, including any vetoes.
        if !covers {
            let ordinary = pipeline.without(Transform::DELETE);
            let raw = if positions {
                PositionView::Full(ordinary.projected_with(text, &mut scratch.projection))
            } else {
                PositionView::Deferred(ordinary.apply_with(text, &mut scratch.projection.text))
            };
            let result = self.scan_joined::<WITNESS>(group, &raw, scratch, goal);
            raw.recycle(scratch);
            result?;
        }
        ControlFlow::Continue(true)
    }

    fn scan_joined<const WITNESS: bool>(
        &self,
        group: &Group,
        view: &PositionView<'_, '_>,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize> {
        let positions = matches!(goal, Goal::First | Goal::Positions);
        if let PositionView::Deferred(flat) = view
            && scratch.gaps.is_empty()
        {
            return self.presence_ids(group, flat, scratch, WITNESS);
        }
        let mut first = matches!(goal, Goal::First);
        let mut crosses = view.gap_test(&scratch.gaps);
        scratch.patterns.begin(0);
        group.index.evidence(view.text(), WITNESS, |pattern, span| {
            // A contiguous hit settles both scopes. Until then the
            // first gapped hit settles just the DELETE subscribers.
            let gap = crosses(&span);
            let scopes = scratch.patterns.mark_scopes(pattern, gap);
            if scopes == 0 {
                return ControlFlow::Continue(());
            }
            let targets = group.targets[pattern]
                .iter()
                .filter(|t| scopes & (1 << u32::from(t.scope == Scope::Compact)) != 0);
            if !positions {
                for target in targets {
                    scratch.ids.notify(self, target.fact, WITNESS)?;
                }
                return ControlFlow::Continue(());
            }
            // The first event always sets a fresh bit. A single copied
            // run preserves strict order and the first subscriber wins ties.
            let winner = if std::mem::take(&mut first)
                && !gap
                && group
                    .index
                    .dfa()
                    .is_some_and(|dfa| dfa.first_starts_earliest(pattern))
                && (matches!(view, PositionView::Packed(..)) || view.projected().copied(&span))
            {
                group.direct_hit(&self.facts, pattern)
            } else {
                None
            };
            let source = view.original(span, &mut |_| unreachable!());
            for target in targets {
                scratch
                    .ranges
                    .entry_or_default(target.fact)
                    .add((source.start, source.end), source.end);
                if let Some(id) = winner {
                    return ControlFlow::Break(id.0);
                }
            }
            ControlFlow::Continue(())
        })
    }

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
            && let Some(masks) = group.local_masks()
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
            ControlFlow::Continue(false)
        ) {
            if let Some(group) = self.raw_expression() {
                let view = PositionView::Deferred(Cow::Borrowed(text));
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
            } else if let [group] = self.groups.as_slice()
                // Literal and local anchor plans can omit expression targets.
                && !group.targets.is_empty()
                && group.local_anchors().is_none()
            {
                if group.normalized_index(text).is_some() {
                    // Stable transitions already carry source spans. Resume at
                    // a projection barrier with the same pending counts.
                    let _ = self.scan_folded::<false, false>(group, text, scratch, goal);
                } else if self.direct_proofs()
                    || !self.aligned_positions(group, text, scratch, goal)
                {
                    self.visit_views::<ALL>(text, scratch, &mut emit);
                }
            } else {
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
            let view = PositionView::Full(Projected::compact_normalized(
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
                PositionView::Full(Projected::folded(text, &mut scratch.projection))
            } else if expression
                && text.len() <= 64
                && matches!(pipeline, Transform::ROMANIZE_COMPACT | Transform::DELETE)
            {
                PositionView::Deferred(pipeline.apply_with(text, &mut scratch.projection.text))
            } else if expression
                && let Some((flat, indices)) = scratch.projection.compact_offsets(pipeline, text)
            {
                PositionView::Packed(flat, indices)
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
        view: PositionView<'_, '_>,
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

    // A completed count permits retirement. Deliver the fact only once
    // at its threshold. Presence-only facts already merge idempotently.
    #[inline]
    fn joined_id(
        &mut self,
        compiled: &Compiled,
        target: &Evidence,
        goal: Goal,
        witness: bool,
    ) -> ControlFlow<usize, bool> {
        if target.threshold != 1 {
            match self.record_count(target.fact, target.threshold) {
                Progress::Pending => return ControlFlow::Continue(false),
                Progress::Settled => return ControlFlow::Continue(true),
                Progress::Reached => {}
            }
        }
        self.ids.joined(compiled, target.fact, goal, witness)?;
        ControlFlow::Continue(true)
    }

    fn record_position(&mut self, segment: &Evidence, source: &Range<usize>) -> Progress {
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

    fn add(&mut self, anchor: (usize, usize), end: usize) {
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
