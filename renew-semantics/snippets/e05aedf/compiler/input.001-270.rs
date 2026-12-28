use std::collections::{BTreeMap, BTreeSet};

use super::{Compiled, Group, GroupPlan};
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
    Filter(Box<Required>),
}

pub(super) struct InputViews {
    bits: u16,
    merged: Group,
    ascii: Option<Box<[Group]>>,
    reduced: Option<ReducedViews>,
    // Changes that would invalidate the shared compact scan.
    join_check: Option<u16>,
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
    if !merged.presence_only || !crate::views::NORMALIZE_NONEMPTY {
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
    let (parsed, rules) = (source.parsed, source.rules);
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
            // Every positive segment needs at least one possible alternative.
            if ascii
                && parsed[id][..rules[id].positive]
                    .iter()
                    .any(|s| s.alternatives.iter().all(|t| !t.literal.is_ascii()))
            {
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
            Group::build(pipeline, ids, source, shared, None, layout, None)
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
    Some(ReducedViews { check, groups })
}

impl InputPlan {
    pub(super) fn build(
        groups: &[Group],
        source: &super::RuleInput<'_>,
        layout: &mut super::facts::Layout,
    ) -> Self {
        let (parsed, rules) = (source.parsed, source.rules);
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
        const MAX_IDENTITY_POSTINGS: usize = 512 * 1024;
        if rules
            .iter()
            .all(|rule| rule.transform == rules[0].transform)
            || groups.iter().map(|g| g.posting_count).sum::<usize>() > MAX_IDENTITY_POSTINGS
        {
            return Self::Separate;
