use std::collections::{BTreeMap, BTreeSet};

use super::{GeneralRules, Group, GroupPlan, group::GroupMode};
use crate::{
    syntax::{Parsed, Segment, UNCONDITIONAL},
    views::{Required, Transform},
};

// Remove transparent suffixes before grouping rules. Every alternative,
// including vetoes, must preserve its occurrences and original byte ranges.
pub(super) fn simplify(
    mut pipeline: Transform,
    segments: &[Segment<'_>],
    budget: &mut usize,
) -> Transform {
    use crate::views::{VARIANT_PRESERVES_ASCII_RUNS, romanization_preserves};
    let suffixes = Transform::ROMANIZE | Transform::VARIANT;
    if !pipeline.intersects(suffixes)
        || !pipeline
            .without(suffixes | Transform::NORMALIZE | Transform::DELETE)
            .is_empty()
    {
        return pipeline;
    }
    let mut terms = segments.iter().flat_map(|s| s.alternatives.iter());
    if !terms
        .clone()
        .all(|t| t.guard == UNCONDITIONAL && t.literal.is_ascii())
    {
        return pipeline;
    }
    if pipeline.contains(Transform::ROMANIZE) {
        // Standalone literal groups already index the replacement pool.
        if pipeline == Transform::ROMANIZE && crate::syntax::is_direct(segments) {
            return pipeline;
        }
        if !terms.all(|t| {
            if *budget == 0 {
                return false;
            }
            *budget -= 1;
            romanization_preserves(&t.literal)
        }) {
            return pipeline;
        }
        pipeline = pipeline.without(Transform::ROMANIZE);
    }
    if VARIANT_PRESERVES_ASCII_RUNS {
        pipeline = pipeline.without(Transform::VARIANT);
    }
    pipeline
}

// Return the views required by a rule, retaining the raw fast path for
// alternative-only existence queries. Deletion preserves every occurrence
// of a stable literal, including multiplicity and original endpoints.
// Word boundaries can change even when the literal itself survives.
pub(super) fn rule_views(
    transform: Transform,
    segments: &[Segment<'_>],
) -> (Transform, Option<Transform>) {
    let literal = transform.literal_pipeline();
    if literal == transform {
        return (transform, None);
    }
    if transform == Transform::DELETE
        && !matches!(segments, [s] if s.threshold == 1 && s.alternatives.len() > 1)
    {
        let mut terms = segments.iter().flat_map(|s| s.alternatives.iter());
        if terms.all(|t| t.guard == UNCONDITIONAL && transform.apply(&t.literal) == t.literal) {
            return (transform, None);
        }
        if let [segment] = segments
            && let [term] = &*segment.alternatives
            && term.guard == UNCONDITIONAL
        {
            // A literal containing a deleted scalar is impossible after
            // deletion.
            return (literal, None);
        }
    }
    (transform, Some(literal))
}

pub(super) enum InputPlan {
    DeleteCovers(u64),
    Separate,
    Identity(Box<InputViews>),
    Combined(Box<Group>),
    Counted(Box<super::masked::DenseBlocks>),
    Filter(Box<Required>),
    NeedsNonAscii,
    AsciiLiterals(Box<[Group]>),
}

pub(super) struct InputViews {
    bits: u16,
    merged: Group,
    folded: Option<Box<FoldedLiterals>>,
    compact_literals: bool,
    ascii: Option<Box<[Group]>>,
    reduced: Option<ReducedViews>,
    // Changes that would invalidate the shared compact scan.
    join_check: Option<u16>,
}

// Whole-result queries for independent words can retire each posting
// separately. Several source spellings may have the same normalized key.
pub(crate) struct FoldedLiterals {
    pub normalized: Option<Box<crate::search::Normalized>>,
    pub index: crate::search::Index,
    pub ascii_folded: bool,
    pub postings: Box<[LiteralPosting]>,
}

pub(crate) struct LiteralPosting {
    pub id: crate::RuleId,
    pub raw: Option<Box<str>>,
}

impl FoldedLiterals {
    fn build(groups: &[Group], source: &super::RuleInput<'_>) -> Option<Box<Self>> {
        use crate::search::Index;
        if !crate::views::NORMALIZE_NONEMPTY
            || !matches!(source.plan, super::EvaluationPlan::Literals)
            || groups.len() != 2
            || groups.iter().all(Group::single_literal_proof)
        {
            return None;
        }
        let mut rows = Vec::with_capacity(source.rules.len());
        for (rule, terms) in source.rules.iter().zip(source.parsed) {
            let [term] = &*terms[0].alternatives else {
                return None;
            };
            let word = term.literal.as_ref();
            let (key, raw) = match rule.transform {
                Transform::NONE if word.len() <= crate::search::MAX_OVERLAP_PATTERN => {
                    (Transform::NORMALIZE.apply(word), Some(Box::from(word)))
                }
                // The parser already normalized this spelling.
                Transform::NORMALIZE => (std::borrow::Cow::Borrowed(word), None),
                _ => return None,
            };
            rows.push((key, LiteralPosting { id: rule.id(), raw }));
        }
        rows.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        if rows
            .chunk_by(|a, b| a.0 == b.0)
            .any(|bucket| bucket.len() >= super::SHARED_FACT_FANOUT)
        {
            return None;
        }
        // Both DFA and trie output chains include every ordinal for equal
        // keys. One ordinal now names exactly one posting and one rule.
        let keys: Vec<_> = rows.iter().map(|row| row.0.as_ref()).collect();
        let (index, ascii_folded) = if crate::views::NORMALIZE_ASCII_FOLD_SAFE
            && let Some(index) = Index::build_ascii_folded(&keys).ok()?
        {
            (index, true)
        } else if !keys[0].as_bytes()[0].is_ascii()
            && let Some(index) = Index::small_dense(&keys)
        {
            (index, false)
        } else {
            (Index::build(&keys, false).ok()?, false)
        };
        let normalized = if !ascii_folded && keys.iter().any(|key| !key.is_ascii()) {
            crate::search::Normalized::shared(&index, true)
                .or_else(|| crate::search::Normalized::build(&keys))
        } else {
            None
        };
        Some(Box::new(Self {
            normalized,
            index,
            ascii_folded,
            postings: rows.into_iter().map(|(_, posting)| posting).collect(),
        }))
    }
}

// A guarded match can disappear even when deletion leaves its literal
// intact. Every alternative matters here, including vetoes.
fn deletion_marks(parsed: &[Parsed<'_>]) -> Option<u64> {
    parsed
        .iter()
        .flat_map(|r| r.iter())
        .flat_map(|s| s.alternatives.iter())
        .try_fold(0, |bits, term| {
            (term.guard == UNCONDITIONAL).then(|| bits | crate::views::deleted_marks(&term.literal))
        })
}

// A contiguous compact occurrence also proves ordinary subscribers.
// This requires a common normalization, no empty replacements, and
// independent evidence for the two scopes (one occurrence suffices).
fn joined_check(merged: &Group, source: &super::RuleInput<'_>) -> Option<u16> {
    if !merged.presence_only() || !crate::views::NORMALIZE_NONEMPTY {
        return None;
    }
    let mut stages = Transform::NONE;
    let mut ordinary = false;
    for rule in source.rules {
        if !rule.transform.contains(Transform::NORMALIZE) || rule.transform.spaced() {
            return None;
        }
        stages |= rule.transform;
        ordinary |= !rule.transform.contains(Transform::DELETE);
    }
    if !ordinary || !stages.contains(Transform::DELETE) || deletion_marks(source.parsed)? != 0 {
        return None;
    }
    Some(if stages == crate::views::ASCII_STAGES {
        0
    } else {
        stages.non_ascii_changes()
    })
}

struct ReducedViews {
    check: u16,
    groups: Box<[Group]>,
    changed: Option<Box<[Group]>>,
}

// A shared predicate decides both plans. Keep the original groups for
// callers that can finish before probing the whole source.
fn shared_barrier(groups: &[Group]) -> Option<ReducedViews> {
    let check = groups.first()?.normalization_check?;
    if check == 0 || !groups.iter().all(|g| g.normalization_check == Some(check)) {
        return None;
    }
    let plan = |answer| {
        let mut result: Box<[Group]> = groups.into();
        for group in &mut result {
            group.normalization_check = answer;
        }
        result
    };
    Some(ReducedViews {
        check,
        groups: plan(Some(0)),
        changed: Some(plan(None)),
    })
}

// Keep the already transformed literals. Only the input pipelines collapse.
// DELETE still distinguishes companion views, including counts and vetoes.
fn reduced_groups(
    ascii: bool,
    groups: &[Group],
    prior: &[Group],
    source: &super::RuleInput<'_>,
    layout: &mut super::facts::Layout,
) -> Option<ReducedViews> {
    let mut check = 0;
    let mut plans = BTreeMap::new();
    let mut changed = false;
    for group in groups {
        // Keep pipelines that translate Han text or numerals intact.
        // Otherwise a single such scalar would prevent every other merge.
        let pipeline = if !ascii
            && group
                .pipeline
                .intersects(Transform::ROMANIZE | Transform::ROMANIZE_COMPACT | Transform::DIGIT)
        {
            group.pipeline
        } else {
            group.pipeline & crate::views::ASCII_STAGES
        };
        if pipeline != group.pipeline {
            changed = true;
            check |= group.pipeline.non_ascii_changes();
        }
        for &super::RuleIndex(id) in &group.rules {
            if ascii && source.requires_non_ascii(id) {
                changed = true;
                continue;
            }
            let (ids, shared) = plans.entry(pipeline).or_insert_with(|| (Vec::new(), false));
            ids.push(id);
            *shared |= group.has_companion;
        }
    }
    if !changed || (!ascii && plans.len() == groups.len()) {
        return None;
    }
    let mut groups: Box<[Group]> = plans
        .into_iter()
        .map(|(pipeline, (mut ids, shared))| {
            // Subscribers tied on a source span must stay in rule ID order.
            ids.sort_unstable();
            // Pruning another pipeline can leave this entire group intact.
            // Match the exact inputs of Group::build, including companion
            // evidence. A clone shares the dictionary and its search index.
            if let Some(same) = groups.iter().chain(prior).find(|g| {
                g.pipeline == pipeline
                    && g.has_companion == shared
                    && g.rules.len() == ids.len()
                    && g.rules.iter().map(|id| id.0).eq(ids.iter().copied())
            }) {
                return Some(same.clone());
            }
            let mode = if shared {
                GroupMode::Shared { pair: None }
            } else {
                GroupMode::Ordinary
            };
            Group::build(pipeline, ids, source, mode, layout)
                .ok()
                .map(|(group, _)| group)
        })
        .collect::<Option<_>>()?;
    // A reduced plan is entered only after these source bits were
    // ruled out. ASCII plans may also supply clones to a reduced plan.
    if !ascii {
        for group in &mut groups {
            if let Some(bits) = &mut group.normalization_check {
                *bits &= !check;
            }
        }
    }
    Some(ReducedViews {
        check,
        groups,
        changed: None,
    })
}

// Bound auxiliary indexes by actual posting volume. One rule may
// contain an arbitrary number of alternative spellings.
pub(super) const MAX_TABLE_POSTINGS: usize = 512 * 1024;

// A joint dictionary replaces both source groups. A combined one is
// optional and keeps independent scans available for early witnesses.
#[derive(Clone, Copy)]
pub(crate) struct FoldedProof<'a> {
    pub group: &'a Group,
    pub has_separate: bool,
}

impl InputPlan {
    #[inline]
    pub(super) fn folded_proof<'a>(
        &'a self,
        groups: &'a [Group],
        plan: &super::EvaluationPlan,
    ) -> Option<FoldedProof<'a>> {
        match self {
            Self::Combined(group) => Some(FoldedProof {
                group,
                has_separate: true,
            }),
            _ if matches!(plan, super::EvaluationPlan::JointFold(_)) => Some(FoldedProof {
                group: &groups[0],
                has_separate: false,
            }),
            _ => None,
        }
    }

    pub(super) fn build(
        groups: &[Group],
        source: &super::RuleInput<'_>,
        layout: &mut super::facts::Layout,
    ) -> Self {
        let (parsed, rules) = (source.parsed, source.rules);
        // ASCII_STAGES proves that transforms preserve the ASCII alphabet.
        // Test compiled alternatives, since a spelling can itself fold to ASCII.
        if let [group] = groups
            && matches!(source.plan, super::EvaluationPlan::Literals)
            && !group.single_literal_proof()
            && group.pipeline != Transform::NONE
        {
            if group.rules.iter().all(|id| source.requires_non_ascii(id.0)) {
                return Self::NeedsNonAscii;
            }
            // Keep the original Unicode plan intact. On ASCII input a
            // normalized spelling requiring a non-ASCII byte cannot occur.
            if group.pipeline == Transform::NORMALIZE
                && !group.ascii_folded
                && group.posting_count <= MAX_TABLE_POSTINGS
                && let Some(mut reduced) = reduced_groups(true, groups, &[], source, layout)
                && let [ascii] = &mut *reduced.groups
                && ascii.ascii_folded
            {
                // Dispatch has proved ASCII, and the index itself folds case.
                // No view preparation or streaming normalization remains.
                ascii.pipeline = Transform::NONE;
                ascii.plan = GroupPlan::AsciiSubset;
                ascii.ascii_folded = false;
                return Self::AsciiLiterals(reduced.groups);
            }
        }
        if groups.len() < 2 {
            return Self::Separate;
        }

        // Romanization changes most Chinese text, so an identity test
        // rarely avoids that view. Try to rule out all positives instead.
        if rules.len() <= 64
            && groups.iter().any(|g| !g.literal_only())
            && groups.iter().any(|g| {
                g.pipeline
                    .intersects(Transform::ROMANIZE | Transform::ROMANIZE_COMPACT)
            })
            && let Some(filter) = required_filter(groups, parsed)
        {
            return Self::Filter(Box::new(filter));
        }

        // With identical subscribers it suffices to show that all
        // ordinary occurrences survive in the compact view.
        // Literal queries can deliver all IDs from an ordinary prefix.
        // Keep their existing normalization pair. More general coverage
        // is for expression plans that need the whole input.
        if let [raw, compact] = groups
            && (!raw.literal_only() || raw.pipeline == Transform::NORMALIZE)
            && !raw.pipeline.spaced()
            && compact.pipeline == raw.pipeline | Transform::DELETE
            && raw.rules == compact.rules
            && let Some(marks) = deletion_marks(parsed)
        {
            return Self::DeleteCovers(marks);
        }

        // A single pipeline already has a cheaper companion check.
        if rules
            .iter()
            .all(|rule| rule.transform == rules[0].transform)
            || groups.iter().map(|g| g.posting_count).sum::<usize>() > MAX_TABLE_POSTINGS
        {
            return Self::Separate;
        }
        // Keep the small independent groups for early witnesses. Spend
        // the merged index budget on one normalized full scan instead.
        // Without independent anchors use the fanout after fact sharing.
        // Multiple subscribers can consume one occurrence of a term.
        if let [raw, normalized] = groups
            && raw.pipeline == Transform::NONE
            && normalized.pipeline == Transform::NORMALIZE
            && crate::views::NORMALIZE_NONEMPTY
            && let Some((Transform::NORMALIZE, remap)) =
                super::plan::joint_fold::<true>(rules, parsed)
        {
            let combined = super::RuleInput {
                plan: &super::EvaluationPlan::JointFold(Transform::NORMALIZE),
                ..*source
            };
            if let Ok((group, _)) = Group::build(
                Transform::NORMALIZE,
                (0..rules.len()).collect(),
                &combined,
                if remap {
                    GroupMode::Remap
                } else {
                    GroupMode::Ordinary
                },
                layout,
            ) && ((groups.iter().all(|g| g.local_anchors().is_none())
                && group.targets.iter().all(|row| {
                    row.len() < super::AnchorPlan::MIN_FANOUT
                        && row.iter().all(|t| t.guard == crate::syntax::UNCONDITIONAL)
                }))
                || super::plan::prefer_joint(&combined, layout.max_fanout(), &group))
            {
                return Self::Combined(Box::new(group));
            }
        }
        let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());
        // The merged group indexes each rule once. It can serve an unchanged
        // input or a compact view that preserves each subscriber's evidence.
        let Ok((merged, _)) = Group::build(
            Transform::NONE,
            (0..rules.len()).collect(),
            source,
            GroupMode::Identity(groups),
            layout,
        ) else {
            return Self::Separate;
        };
        let ascii = reduced_groups(true, groups, std::slice::from_ref(&merged), source, layout)
            .map(|plan| plan.groups);
        let prior = ascii
            .as_deref()
            .unwrap_or_else(|| std::slice::from_ref(&merged));
        let reduced =
            reduced_groups(false, groups, prior, source, layout).or_else(|| shared_barrier(groups));
        Self::Identity(Box::new(InputViews {
            join_check: joined_check(&merged, source),
            folded: FoldedLiterals::build(groups, source),
            // The ordinary group already indexes both sets of subscribers.
            // Only a single spelling per rule can retire on its first valid end.
            compact_literals: crate::views::NORMALIZE_NONEMPTY
                && matches!(groups, [ordinary, compact]
                    if ordinary.pipeline == Transform::NORMALIZE
                        && compact.pipeline == crate::views::ASCII_STAGES
                        && ordinary.rules.len() == rules.len()
                        && ordinary.single_posting_literals())
                && deletion_marks(parsed) == Some(0),
            bits,
            merged,
            ascii,
            reduced,
        }))
    }
}

// Below this size a source check can pay for itself by avoiding a scan.
// The necessary-substring filter has no length limit.
const MAX_IDENTITY_BYTES: usize = 64;

impl GeneralRules {
    pub(crate) fn direct_majority(&self) -> Option<&Group> {
        let [group] = self.groups.as_slice() else {
            return None;
        };
        matches!(
            group.plan,
            GroupPlan::Expressions {
                direct_majority: true,
                ..
            }
        )
        .then_some(group)
    }
}

impl Group {
    #[inline]
    pub(crate) fn normalized_literal_start(
        &self,
        text: &str,
    ) -> Option<(&crate::search::Normalized, usize)> {
        let index = self.normalized_prefix_index(text)?;
        let offset = if text.len() >= crate::search::MIN_BLOCK_BYTES
            && let Some(starts) = &self.starts
        {
            index.skip(&self.index, starts, text)
        } else {
            0
        };
        Some((index, offset))
    }

    // Complete queries retain the tiled scanner for long residual views.
    // A projection retry can only materialize the unproved suffix.
    #[inline]
    pub(crate) fn normalized_literal_scan(
        &self,
        text: &str,
    ) -> Option<(&crate::search::Normalized, usize)> {
        // Shared lead bits only accelerate early answers. Keep the
        // existing complete scan without a second prefix preflight.
        if text.len() >= crate::search::MIN_BLOCK_BYTES
            && self.starts.as_ref().is_some_and(|probe| probe.clustered)
        {
            return None;
        }
        let (index, start) = self.normalized_literal_start(text)?;
        if text.len() >= crate::search::MIN_BLOCK_BYTES
            && (start == 0 || text.len() - start > crate::views::CACHE_BYTES)
        {
            return None;
        }
        Some((index, start))
    }

    pub(crate) fn normalized_index(&self, text: &str) -> Option<&crate::search::Normalized> {
        if text.len() >= crate::search::MIN_BLOCK_BYTES {
            return None;
        }
        self.normalized_prefix_index(text)
    }

    #[inline]
    pub(crate) fn normalized_prefix_index(&self, text: &str) -> Option<&crate::search::Normalized> {
        // DELETE companions share this dictionary but still need deletion.
        if self.pipeline != Transform::NORMALIZE {
            return None;
        }
        let index = self.normalized.as_ref()?;
        crate::search::Normalized::preferred_prefix(text).then_some(index)
    }

    #[inline]
    pub(crate) fn search_pipeline(&self, text: &str) -> Transform {
        self.pipeline_for(text, None)
    }

    #[inline]
    pub(crate) fn pipeline_for(&self, text: &str, mask: Option<u16>) -> Transform {
        if self.romanized_tokens().is_some()
            || (self.ascii_folded && crate::views::only_ascii_case_changes(text))
            || (self.emoji_inert && !crate::views::emoji_deletion(text))
        {
            Transform::NONE
        } else if let Some(check) = self.normalization_check
            && (check == 0
                || mask.filter(|m| *m != u16::MAX).map_or_else(
                    || text.is_ascii() || !crate::views::may_change(text, check),
                    |m| m & check == 0,
                ))
        {
            // No term contains an edited scalar or its nonempty ASCII
            // replacement. Deletion can still join the surrounding runs.
            self.pipeline & Transform::DELETE
        } else {
            self.pipeline
        }
    }
}

fn delete_inert(text: &str, mask: Option<u16>) -> bool {
    mask.map_or_else(
        || Transform::unchanged_by_delete(text),
        |m| m & Transform::DELETE.bits() == 0,
    )
}

impl InputViews {
    // Preserve the tiled scan for long inputs and reduced plans that
    // already eliminate one or both scanners for ASCII input.
    fn merge_literals(&self, text: &str) -> bool {
        text.len() <= crate::views::CACHE_BYTES
            && !(self.ascii.as_deref().is_some_and(|groups| groups.len() < 2) && text.is_ascii())
    }
}

impl GeneralRules {
    pub(crate) fn folded_literals(&self, text: &str) -> Option<&FoldedLiterals> {
        let InputPlan::Identity(views) = &self.input else {
            return None;
        };
        let folded = views.folded.as_deref()?;
        views.merge_literals(text).then_some(folded)
    }

    pub(crate) fn compact_literals(&self, text: &str) -> Option<&Group> {
        let InputPlan::Identity(views) = &self.input else {
            return None;
        };
        (views.compact_literals && views.merge_literals(text)).then(|| &self.groups[0])
    }

    pub(crate) fn counted_index(&self) -> Option<(&Group, &super::masked::DenseBlocks)> {
        match &self.input {
            InputPlan::Counted(table) => Some((&self.groups[0], table)),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn folded_proof(&self) -> Option<FoldedProof<'_>> {
        self.input.folded_proof(&self.groups, &self.evaluation_plan)
    }

    pub(crate) fn combined_index(&self) -> Option<&Group> {
        match &self.input {
            InputPlan::Combined(group) => Some(group),
            _ => None,
        }
    }

    // A normalization pair can check ordinary coverage as it compacts.
    // Extra scalar folds travel with the compact projection.
    pub(crate) fn witness_index(&self, text: &str) -> Option<&Group> {
        match &self.input {
            InputPlan::DeleteCovers(0) => {
                let group = &self.groups[1];
                (group.presence_only()
                    && (group.pipeline == crate::views::ASCII_STAGES
                        || group.pipeline.compact_normalized(text)))
                .then_some(group)
            }
            // On ASCII, the ordinary view can settle a witness cheaply
            // before a mixed dictionary needs a map of deletion cuts.
            InputPlan::Identity(views) if views.join_check == Some(0) && !text.is_ascii() => {
                Some(&views.merged)
            }
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn joined_index(&self, text: &str) -> Option<&Group> {
        let InputPlan::Identity(views) = &self.input else {
            return None;
        };
        let check = views.join_check?;
        if check != 0 && crate::views::may_change(text, check) {
            return None;
        }
        Some(&views.merged)
    }

    // Only a single normalized group is eligible. The input has
    // already been checked, so do not classify it again during selection.
    #[inline]
    pub(crate) fn ascii_literal_view(&self) -> Option<&Group> {
        match &self.input {
            InputPlan::NeedsNonAscii => None,
            _ => self.ascii_literals().or_else(|| self.groups.first()),
        }
    }

    #[inline]
    pub(crate) fn ascii_literals(&self) -> Option<&Group> {
        match &self.input {
            InputPlan::AsciiLiterals(groups) => groups.first(),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn input_groups(&self, text: &str, mask: Option<u16>, early: bool) -> &[Group] {
        match &self.input {
            // Witness queries can often finish before a whole-input check.
            InputPlan::DeleteCovers(marks) if !early => {
                // Prefer the raw view when a short input needs no deletions.
                // Otherwise one compact scan can still cover both views.
                if text.len() <= MAX_IDENTITY_BYTES && delete_inert(text, mask) {
                    &self.groups[..1]
                } else if crate::views::delete_covers(text, self.groups[0].pipeline, *marks) {
                    &self.groups[1..]
                } else {
                    &self.groups
                }
            }
            InputPlan::NeedsNonAscii if text.is_ascii() => &[],
            // Preserve prefix early exits on long witness queries.
            InputPlan::AsciiLiterals(groups)
                if (!early || text.len() < crate::search::MIN_BLOCK_BYTES) && text.is_ascii() =>
            {
                groups
            }
            InputPlan::Filter(filter) if !filter.possible(text) => &[],
            InputPlan::Identity(views) => {
                // Shared views use all bits set when no source mask was computed.
                let unchanged = |bits| {
                    mask.filter(|&m| m != u16::MAX)
                        .map_or_else(|| !crate::views::may_change(text, bits), |m| m & bits == 0)
                };
                if text.len() <= MAX_IDENTITY_BYTES && unchanged(views.bits) {
                    std::slice::from_ref(&views.merged)
                } else if let Some(ascii) = &views.ascii
                    && text.is_ascii()
                {
                    ascii
                } else if let Some(plan) = &views.reduced
                    // A shared predicate saves no scanners. Even all IDs
                    // can settle within a prefix, so reserve long-input
                    // probes for exhaustive plans that merge scanners.
                    && (text.len() < 4096 || (!early && plan.changed.is_none()))
                {
                    if unchanged(plan.check) {
                        &plan.groups
                    } else {
                        plan.changed.as_deref().unwrap_or(&self.groups)
                    }
                } else {
                    &self.groups
                }
            }
            _ => &self.groups,
        }
    }

    pub(crate) fn query_groups<'a>(
        &'a self,
        text: &str,
        mask: Option<u16>,
        early: bool,
    ) -> impl Iterator<Item = &'a Group> {
        let groups = self.input_groups(text, mask, early);
        Self::active_groups(groups, text, mask)
    }

    // A pair with identical subscriptions has no local proof or prefix
    // plan. Consume its compact expression group before entering the
    // regular loop. Only a conflicting edit requires the ordinary group.
    pub(crate) fn remaining_groups(
        &self,
        text: &str,
        mask: Option<u16>,
        early: bool,
        consume: impl FnOnce(&Group, &mut bool),
    ) -> &[Group] {
        if !early
            && matches!(self.input, InputPlan::DeleteCovers(0))
            && !self.literal_queries()
            && self.groups[1].pipeline.compact_normalized(text)
        {
            let mut covers = true;
            consume(&self.groups[1], &mut covers);
            &self.groups[..usize::from(!covers)]
        } else {
            self.input_groups(text, mask, early)
        }
    }

    pub(crate) fn active_groups<'a>(
        groups: &'a [Group],
        text: &str,
        mask: Option<u16>,
    ) -> impl Iterator<Item = &'a Group> {
        let mut delete_unchanged = None;
        groups.iter().filter(move |group| {
            let pipeline = group.pipeline;
            // Only skip a redundant companion. The input plan may
            // already have selected the compact view on its own.
            if groups.len() == 1
                || text.len() > MAX_IDENTITY_BYTES
                || pipeline == Transform::DELETE
                || !pipeline.contains(Transform::DELETE)
            {
                return true;
            }
            !*delete_unchanged.get_or_insert_with(|| delete_inert(text, mask))
        })
    }
}

// A satisfied rule needs an alternative from every positive segment.
// Pick one segment, then include every eligible view of each alternative.
// Other evidence can still come from a different view.
fn required_filter(groups: &[Group], parsed: &[Parsed<'_>]) -> Option<Required> {
    let mut keys = BTreeSet::new();
    for group in groups {
        for &super::RuleIndex(id) in &group.rules {
            let segment = parsed[id]
                .iter()
                .filter(|s| !s.negative)
                .max_by_key(|s| s.alternatives.iter().map(|a| a.literal.len()).min())?;
            for term in segment.alternatives.iter() {
                let n = term.literal.chars().count();
                let start = n.saturating_sub(3) / 2;
                let key = term.literal.chars().skip(start).take(3).collect::<Vec<_>>();
                if group.pipeline.spaced() && key.contains(&' ') {
                    return None;
                }
                keys.insert((group.pipeline, key));
                if keys.len() > 32 {
                    return None;
                }
            }
        }
    }
    Required::build(
        &keys
            .iter()
            .map(|(p, k)| (*p, k.as_slice()))
            .collect::<Vec<_>>(),
    )
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/input.rs"]
mod tests;
