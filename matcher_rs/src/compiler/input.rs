//! Source-dependent group selection for dictionaries with multiple views.

use std::collections::BTreeSet;

use super::{Compiled, CompiledRule, Group};
use crate::{
    syntax::{Segment, UNCONDITIONAL},
    views::{Required, Transform},
};

/// Return the views required by a rule, retaining the raw fast path for
/// alternative-only existence queries. Deletion preserves every occurrence
/// of a stable literal, including multiplicity and original endpoints.
/// Word boundaries can change even when the literal itself survives.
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
    Identity(Box<(u8, Group)>),
    Filter(Box<Required>),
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
                    .intersects(Transform::ROMANIZE | Transform::ROMANIZE_CHAR)
            })
            && let Some(filter) = required_filter(groups, parsed)
        {
            return Self::Filter(Box::new(filter));
        }

        // Rules are sorted by pipeline. A lone Delete pipeline already
        // has a cheaper test for skipping its redundant companion.
        const MAX_IDENTITY_POSTINGS: usize = 512 * 1024;
        if rules[0].transform == rules[rules.len() - 1].transform
            || groups.iter().map(|g| g.subscribers.len()).sum::<usize>() > MAX_IDENTITY_POSTINGS
        {
            return Self::Separate;
        }
        let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());
        match Group::build(Transform::NONE, (0..rules.len()).collect(), parsed, rules) {
            Ok(group) => Self::Identity(Box::new((bits, group))),
            Err(_) => Self::Separate,
        }
    }

    pub(super) fn heap_bytes(&self) -> usize {
        match self {
            Self::Separate => 0,
            Self::Identity(pair) => size_of_val(&**pair) + pair.1.heap_bytes(),
            Self::Filter(filter) => filter.heap_bytes(),
        }
    }
}

// Below this size a source check can pay for itself by avoiding a scan.
// The necessary-substring filter has no length limit.
const MAX_IDENTITY_BYTES: usize = 64;

impl Compiled {
    #[inline]
    pub(super) fn input_groups(&self, text: &str) -> &[Group] {
        match &self.input {
            InputPlan::Filter(filter) if !filter.possible(text) => &[],
            InputPlan::Identity(pair)
                if text.len() <= MAX_IDENTITY_BYTES && !crate::views::may_change(text, pair.0) =>
            {
                std::slice::from_ref(&pair.1)
            }
            _ => &self.groups,
        }
    }

    pub(crate) fn query_groups<'a>(&'a self, text: &str) -> impl Iterator<Item = &'a Group> {
        self.query_groups_with_mask(text, None)
    }

    pub(crate) fn query_groups_with_mask<'a>(
        &'a self,
        text: &str,
        mask: Option<u8>,
    ) -> impl Iterator<Item = &'a Group> {
        let (mut delete, mut variant_delete) = (None, None);
        self.input_groups(text).iter().filter(move |group| {
            let pipeline = group.pipeline;
            // Combined DELETE rules also belong to the earlier literal
            // pipeline. Exact DELETE can own sole literals; avoid rescanning
            // long inputs.
            if text.len() <= MAX_IDENTITY_BYTES
                && pipeline != Transform::DELETE
                && pipeline.contains(Transform::DELETE)
            {
                let unchanged = if pipeline.contains(Transform::VARIANT_NORM) {
                    &mut variant_delete
                } else {
                    &mut delete
                };
                // Reuse the source mask when shared views already computed it.
                if *unchanged.get_or_insert_with(|| match mask {
                    Some(mask) => {
                        mask & (pipeline & (Transform::VARIANT_NORM | Transform::DELETE)).bits()
                            == 0
                    }
                    None => pipeline.unchanged_through_delete(text),
                }) {
                    return false;
                }
            }
            true
        })
    }
}

// A satisfied rule needs an alternative from every positive segment.
// Pick one segment, then include every eligible view of each alternative.
// Other evidence can still come from a different view.
fn required_filter(groups: &[Group], parsed: &[Vec<Segment>]) -> Option<Required> {
    let mut keys = BTreeSet::new();
    for group in groups {
        for &id in &group.rules {
            let segment = parsed[id]
                .iter()
                .filter(|s| !s.negative)
                .max_by_key(|s| s.alternatives.iter().map(|a| a.literal.len()).min())?;
            for term in &segment.alternatives {
                let n = term.literal.chars().count();
                let start = n.saturating_sub(3) / 2;
                let key = term.literal.chars().skip(start).take(3).collect::<Vec<_>>();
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
mod tests {
    use std::sync::Arc;

    use super::{InputPlan, Transform as P};
    use crate::Matcher;

    #[test]
    fn filter_requires_a_witness_in_any_eligible_view() {
        let mut matcher = Matcher::builder()
            .add_rule(1, P::ROMANIZE_CHAR, "天气|日历")
            .add_rule(2, P::DELETE, "a-b&ab~cancel")
            .add_rule(3, P::NORMALIZE, "ffi&ffi~bad")
            .add_rule(4, P::VARIANT_NORM | P::DELETE | P::NORMALIZE, "臺灣&中國")
            .build()
            .unwrap();
        assert!(matches!(matcher.compiled.input, InputPlan::Filter(_)));
        assert!(matcher.compiled.input_groups("xyz").is_empty());
        let texts = [
            "xyz",
            "天气",
            "tianqi",
            "a-b",
            "a-bcancel",
            "ﬃﬃ",
            "ﬃﬃbad",
            "臺-灣 中國",
            "🙂日历",
        ];
        let snapshot = |m: &Matcher, text: &str| {
            let mut words = m
                .match_ids(text)
                .into_iter()
                .map(|r| m.rule(r).unwrap().expression.to_owned())
                .collect::<Vec<_>>();
            words.sort();
            let first = m
                .find(text)
                .map(|r| (r.start, r.end, m.rule(r.id).unwrap().expression.to_owned()));
            (words, first, m.is_match(text))
        };
        let actual = texts.map(|s| snapshot(&matcher, s));
        Arc::get_mut(&mut matcher.compiled).unwrap().input = InputPlan::Separate;
        assert_eq!(actual, texts.map(|s| snapshot(&matcher, s)));
    }
}
