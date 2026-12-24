use std::collections::{BTreeMap, BTreeSet};

use super::{Compiled, CompiledRule, Group, GroupPlan};
use crate::{
    syntax::{Segment, UNCONDITIONAL},
    views::{Required, Transform},
};

// Remove transparent suffixes before grouping rules. Every alternative,
// including vetoes, must preserve its occurrences and original byte ranges.
pub(super) fn simplify(
    mut pipeline: Transform,
    segments: &[Segment],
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
    let mut terms = segments.iter().flat_map(|s| &s.alternatives);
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
    segments: &[Segment],
) -> (Transform, Option<Transform>) {
    let literal = transform.literal_pipeline();
    if literal == transform {
        return (transform, None);
    }
    if transform == Transform::DELETE
        && !matches!(segments, [s] if s.threshold == 1 && s.alternatives.len() > 1)
    {
        let mut terms = segments.iter().flat_map(|s| &s.alternatives);
        if terms
            .all(|t| t.guard == UNCONDITIONAL && transform.apply(&t.literal) == t.literal.as_str())
        {
            return (transform, None);
        }
        if let [segment] = segments
            && let [term] = segment.alternatives.as_slice()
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
    Separate,
    Identity(Box<InputViews>),
    Filter(Box<Required>),
}

pub(super) struct InputViews {
    bits: u16,
    merged: Group,
    ascii: Option<Box<[Group]>>,
    reduced: Option<ReducedViews>,
}

struct ReducedViews {
    check: u16,
    groups: Box<[Group]>,
}

fn input_group(
    pipeline: Transform,
    ids: Vec<usize>,
    shared: bool,
    parsed: &[Vec<Segment>],
    rules: &[CompiledRule],
) -> Option<Group> {
    let mut group = Group::build(pipeline, ids, parsed, rules, shared).ok()?;
    if let Some(plan) = group.local_plan(parsed) {
        group.plan = plan;
    }
    Some(group)
}

// Keep the already transformed literals. Only the input pipelines collapse.
// DELETE still distinguishes companion views, including counts and vetoes.
fn reduced_groups(
    ascii: bool,
    groups: &[Group],
    parsed: &[Vec<Segment>],
    rules: &[CompiledRule],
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
            check |= group.pipeline.without(pipeline).bits();
            // Deletion cannot introduce new scalars. Normalization can
            // activate a later stage, e.g. ⾒ -> 見 -> 见.
            if pipeline.contains(Transform::NORMALIZE) {
                check |= crate::views::NON_ASCII_FOLD;
            }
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
    let groups = plans
        .into_iter()
        .map(|(pipeline, (mut ids, shared))| {
            // Subscribers tied on a source span must stay in rule ID order.
            ids.sort_unstable();
            input_group(pipeline, ids, shared, parsed, rules)
        })
        .collect::<Option<_>>()?;
    Some(ReducedViews { check, groups })
}

impl InputPlan {
    pub(super) fn build(groups: &[Group], parsed: &[Vec<Segment>], rules: &[CompiledRule]) -> Self {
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

        // A lone Delete pipeline already
        // has a cheaper test for skipping its redundant companion.
        const MAX_IDENTITY_POSTINGS: usize = 512 * 1024;
        if rules
            .iter()
            .all(|rule| rule.transform == rules[0].transform)
            || groups.iter().map(|g| g.subscribers.len()).sum::<usize>() > MAX_IDENTITY_POSTINGS
        {
            return Self::Separate;
        }
        let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());
        // The merged group is used only when every pipeline leaves the input
        // unchanged. Each rule occurs once, so it needs no companion evidence.
        let Some(merged) = input_group(
            Transform::NONE,
            (0..rules.len()).collect(),
            false,
            parsed,
            rules,
        ) else {
            return Self::Separate;
        };
        let ascii = reduced_groups(true, groups, parsed, rules).map(|plan| plan.groups);
        let reduced = reduced_groups(false, groups, parsed, rules);
        Self::Identity(Box::new(InputViews {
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

impl Compiled {
    // Other views can change offsets and require cross-group tie breaking.
    pub(crate) fn direct_majority_identity(&self, text: &str) -> Option<&Group> {
        let [group] = self.groups.as_slice() else {
            return None;
        };
        (matches!(group.plan, GroupPlan::DirectMajority)
            && group.search_pipeline(text) == Transform::NONE)
            .then_some(group)
    }
}

impl Group {
    #[inline]
    pub(crate) fn search_pipeline(&self, text: &str) -> Transform {
        if self.romanized_tokens().is_some()
            || (self.ascii_folded && text.is_ascii())
            || (self.emoji_inert && !crate::views::emoji_deletion(text))
        {
            Transform::NONE
        } else {
            self.pipeline
        }
    }
}

impl Compiled {
    #[inline]
    pub(crate) fn input_groups(&self, text: &str, mask: Option<u16>, early: bool) -> &[Group] {
        match &self.input {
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
                    // Long witness and first queries can finish in a prefix.
                    // Do not decode the entire input just to select a plan.
                    && (!early || text.len() < 4096)
                    && unchanged(plan.check)
                {
                    &plan.groups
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
        let mut delete_unchanged = None;
        self.input_groups(text, mask, early)
            .iter()
            .filter(move |group| {
                let pipeline = group.pipeline;
                // A combined DELETE pipeline has a companion without DELETE.
                // DELETE runs first, so this check is shared by all companions.
                if text.len() > MAX_IDENTITY_BYTES
                    || pipeline == Transform::DELETE
                    || !pipeline.contains(Transform::DELETE)
                {
                    return true;
                }
                let skip = *delete_unchanged.get_or_insert_with(|| match mask {
                    Some(mask) => mask & Transform::DELETE.bits() == 0,
                    None => Transform::unchanged_by_delete(text),
                });
                !skip
            })
    }
}

// A satisfied rule needs an alternative from every positive segment.
// Pick one segment, then include every eligible view of each alternative.
// Other evidence can still come from a different view.
fn required_filter(groups: &[Group], parsed: &[Vec<Segment>]) -> Option<Required> {
    let mut keys = BTreeSet::new();
    for group in groups {
        for &super::RuleIndex(id) in &group.rules {
            let segment = parsed[id]
                .iter()
                .filter(|s| !s.negative)
                .max_by_key(|s| s.alternatives.iter().map(|a| a.literal.len()).min())?;
            for term in &segment.alternatives {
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
