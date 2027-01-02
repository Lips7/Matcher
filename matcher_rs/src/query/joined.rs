//! Scan shared dictionaries for witnesses, IDs and source ranges.
//! Folded hits must pass the checks of their own scope. A compact hit
//! crossing a deletion proves only the deletion-tolerant scope.
use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use super::{Goal, Scratch, scratch::Progress};
use crate::{
    Match,
    compiler::{Evidence, GeneralRules, Group, Scope},
    views::{Projected, Transform},
};

pub(super) enum Coverage {
    Complete,
    Separate,
}

// A shared prefix must support later transformations. A final expression
// view only needs to resolve the two endpoints of a nonempty match.
pub(super) enum ScanView<'a, 'b> {
    Shared(&'b Projected<'a>),
    Full(Projected<'a>),
    Deferred(Cow<'a, str>),
    Packed(String, Vec<u16>),
}

impl ScanView<'_, '_> {
    fn compact<'a>(
        pipeline: Transform,
        source: &'a str,
        scratch: &mut Scratch,
        positions: bool,
        covers: &mut bool,
    ) -> ScanView<'a, 'a> {
        if let Some((flat, offsets)) = scratch.projection.compact_offsets(pipeline, source) {
            ScanView::Packed(flat, offsets)
        } else if positions {
            ScanView::Full(Projected::compact_normalized(
                pipeline,
                source,
                &mut scratch.projection,
                covers,
            ))
        } else {
            ScanView::Deferred(pipeline.compact_with_gaps(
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
            ScanView::Full(p) => Some(p.gap_test()),
            _ => None,
        };
        let mut id_gaps = gaps.gap_test();
        move |span: &Range<usize>| match self {
            ScanView::Packed(_, offsets) => {
                usize::from(offsets[span.end - 1] - offsets[span.start]) + 1 != span.len()
            }
            ScanView::Deferred(_) => id_gaps(span),
            _ => projected_gaps.as_mut().is_some_and(|test| test(span)),
        }
    }

    pub(super) fn text(&self) -> &str {
        match self {
            Self::Packed(text, _) => text,
            Self::Deferred(text) => text,
            Self::Full(view) => &view.text,
            Self::Shared(view) => &view.text,
        }
    }

    pub(super) fn original(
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

    pub(super) fn projected(&self) -> &Projected<'_> {
        match self {
            Self::Shared(view) => view,
            Self::Full(view) => view,
            Self::Packed(..) | Self::Deferred(_) => unreachable!(),
        }
    }

    pub(super) fn recycle(self, scratch: &mut Scratch) {
        match self {
            Self::Packed(flat, indices) => scratch.projection.recycle_offsets(flat, indices),
            Self::Deferred(text) => {
                // Only deferred compact scans record deletion cuts. Expire
                // them before a possible ordinary scan of the same input.
                scratch.gaps.clear();
                scratch.projection.text.recycle(text);
            }
            Self::Full(view) => view.recycle(&mut scratch.projection),
            Self::Shared(_) => {}
        }
    }
}

const WITNESS_PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
const WITNESS_PROBE: usize = 4 * WITNESS_PREFIX;

impl GeneralRules {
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
    pub(super) fn compact_positions(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        output: &mut Vec<Match>,
    ) -> bool {
        let pipeline = crate::views::ASCII_STAGES;
        let mut covers = true;
        let view = ScanView::compact(pipeline, text, scratch, true, &mut covers);
        // A deleted expansion such as ™ → tm can hide an earlier
        // ordinary hit. Decide coverage before publishing any result.
        if covers {
            let mut crosses = view.gap_test(&scratch.gaps);
            let rules = &self.rules;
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
        covers
    }

    // Break carries a winning rule. On a miss the caller still needs to
    // know whether the scan covered every view.
    #[inline(always)]
    pub(super) fn joined_proofs(
        &self,
        text: &str,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize, Coverage> {
        if let Some(proof) = self.folded_proof() {
            let group = proof.group;
            // Neither scope can satisfy a mandatory non-ASCII segment.
            if group.requires_non_ascii && text.is_ascii() {
                return ControlFlow::Continue(Coverage::Complete);
            }
            if matches!(goal, Goal::Witness) {
                // A separate raw index can settle a witness in one pass.
                // Preserve it for short stable byte scans, where checking
                // every folded spelling can cost more than a second pass.
                let separate = proof.has_separate && group.raw_words.is_empty();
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
                        None => ControlFlow::Continue(Coverage::Complete),
                    };
                }
                if let Some(result) = self.packed_witness(group, text, false) {
                    return result.map_continue(|()| Coverage::Complete);
                }
                // In a single witness window stable scalar labels can
                // settle both scopes without a second normalization pass.
                if separate && (group.normalized.is_none() || text.len() >= 2 * WITNESS_PREFIX) {
                    return ControlFlow::Continue(Coverage::Separate);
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
                    return ControlFlow::Continue(Coverage::Complete);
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
            let positions = goal.needs_positions();
            if positions && self.aligned_positions(group, text, scratch, goal) {
                return ControlFlow::Continue(Coverage::Complete);
            }
            if !group.raw_words.is_empty() {
                // With scalar labels we can search both sets of keys
                // immediately. Bound any projection after an unaligned
                // edit to the same budget as a whole-input case check.
                if matches!(goal, Goal::Witness)
                    && text.len() > WITNESS_PREFIX
                    && (group.normalized.is_none() || text.len() > WITNESS_PROBE)
                {
                    return ControlFlow::Continue(Coverage::Separate);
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
                return ControlFlow::Continue(Coverage::Complete);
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
            if group.presence_only() || !group.route_limits.is_empty() {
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
        ControlFlow::Continue(Coverage::Separate)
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
        scratch.begin_terms();
        group.independent_evidence(text, true, |pattern, span| {
            for target in &*group.targets[pattern] {
                if target.scope == Scope::Raw {
                    if !group.exact_spelling(text, pattern, span.clone())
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

    // A single expression view may use the same scanners as a folded pair.
    // Other plans retain their own position bounds and projection logic.
    #[inline]
    pub(super) fn single_view_positions(
        &self,
        text: &str,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> bool {
        let [group] = self.groups.as_slice() else {
            return false;
        };
        // Literal and local anchor plans can omit expression targets.
        if group.targets.is_empty() || group.local_anchors().is_some() {
            return false;
        }
        if group.normalized_index(text).is_some() {
            // Stable transitions carry source spans. Resume at a projection
            // barrier with the same pending counts.
            let _ = self.scan_folded::<false, false>(group, text, scratch, goal);
            return true;
        }
        !self.direct_proofs() && self.aligned_positions(group, text, scratch, goal)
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
                    && !*raw
                        .get_or_insert_with(|| group.exact_spelling(text, pattern, span.clone()))
                {
                    return ControlFlow::Continue(());
                }
                if POS {
                    let progress = scratch.record_position(target, &span);
                    if progress != Progress::Pending {
                        pending -= 1;
                    }
                } else {
                    scratch.joined_id(self, target, goal)?;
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
    ) -> ControlFlow<usize, Coverage> {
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
            return ControlFlow::Continue(Coverage::Complete);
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
        let positions = goal.needs_positions();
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
                    complete &= scratch.joined_id(self, target, goal)?;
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
    ) -> ControlFlow<usize, Coverage> {
        use crate::syntax::{UNCONDITIONAL, boundary};
        // The scalar prefix can still settle a witness. A retiring byte
        // scan collects all nominations, even for a witness request.
        let prefix_goal = goal;
        let goal = match goal {
            Goal::Witness if RETIRE => Goal::Ids,
            other => other,
        };
        let positions = goal.needs_positions();
        let witness = matches!(goal, Goal::Witness);
        // Grow witness windows until a positive rule settles. A possible
        // veto still requires evidence from the entire document.
        let mut prefix = !REMAPPED && witness && text.len() >= 2 * WITNESS_PREFIX;
        let mut size = WITNESS_PREFIX;
        let mut tail = text;
        let mut consumed = 0;
        scratch.positions.clear();
        scratch.begin_terms();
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
                    return ControlFlow::Continue(Coverage::Complete);
                }
            }
            let cut = if RETIRE && !REMAPPED {
                self.scan_normalized::<true>(index, group, text, scratch, prefix_goal)?
            } else {
                self.scan_normalized::<false>(index, group, text, scratch, prefix_goal)?
            };
            let Some(cut) = cut else {
                scratch.finish_positions();
                return ControlFlow::Continue(Coverage::Complete);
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
                return ControlFlow::Continue(Coverage::Complete);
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
                            complete &= scratch.joined_id(self, target, goal)?;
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
            let rules = &self.rules;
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
                scratch.begin_terms();
                prefix = false;
            }
        }
        scratch.finish_positions();
        ControlFlow::Continue(Coverage::Complete)
    }

    #[inline(never)]
    fn joined_views<const WITNESS: bool>(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
        mut goal: Goal,
    ) -> ControlFlow<usize, Coverage> {
        let positions = goal.needs_positions();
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
                ScanView::Deferred(if source.is_ascii() {
                    pipeline.apply_with(source, &mut scratch.projection.text)
                } else {
                    pipeline.compact_text(source, &mut scratch.projection.text, &mut covers)
                })
            } else {
                ScanView::compact(pipeline, source, scratch, positions || head, &mut covers)
            };
            // A remaining ordinary scan may supply an earlier proof.
            if positions && !covers {
                goal = Goal::Positions;
            }
            let result = self.scan_joined::<WITNESS>(group, &compact, scratch, goal);
            let next =
                (head && result.is_continue()).then(|| compact.overlap_start(width, source.len()));
            compact.recycle(scratch);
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
                ScanView::Full(ordinary.projected_with(text, &mut scratch.projection))
            } else {
                ScanView::Deferred(ordinary.apply_with(text, &mut scratch.projection.text))
            };
            let result = self.scan_joined::<WITNESS>(group, &raw, scratch, goal);
            raw.recycle(scratch);
            result?;
        }
        ControlFlow::Continue(Coverage::Complete)
    }

    fn scan_joined<const WITNESS: bool>(
        &self,
        group: &Group,
        view: &ScanView<'_, '_>,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize> {
        let positions = goal.needs_positions();
        if let ScanView::Deferred(flat) = view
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
                && (matches!(view, ScanView::Packed(..)) || view.projected().copied(&span))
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
}

impl Scratch {
    // A completed count permits retirement. Deliver the fact only once
    // at its threshold. Presence-only facts already merge idempotently.
    #[inline]
    fn joined_id(
        &mut self,
        compiled: &GeneralRules,
        target: &Evidence,
        goal: Goal,
    ) -> ControlFlow<usize, bool> {
        if target.threshold != 1 {
            match self.record_count(target.fact, target.threshold) {
                Progress::Pending => return ControlFlow::Continue(false),
                Progress::Settled => return ControlFlow::Continue(true),
                Progress::Reached => {}
            }
        }
        if matches!(goal, Goal::MaskedIds) {
            self.ids.mask_fact(compiled, target.fact);
        } else {
            self.ids
                .notify(compiled, target.fact, matches!(goal, Goal::Witness))?;
        }
        ControlFlow::Continue(true)
    }
}
