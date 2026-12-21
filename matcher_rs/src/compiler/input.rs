//! Source-dependent group selection for dictionaries with multiple views.

use std::collections::BTreeSet;

use super::{Group, Rule};
use crate::{
    syntax::Segment,
    views::{ProcessType, Required},
};

pub(super) enum InputPlan {
    Separate,
    Identity(Box<(u8, Group)>),
    Filter(Box<Required>),
}

impl InputPlan {
    pub(super) fn build(groups: &[Group], parsed: &[Vec<Segment>], rules: &[Rule]) -> Self {
        if groups.len() < 2 {
            return Self::Separate;
        }

        // Romanization changes most Chinese text, so an identity test
        // rarely avoids that view. Try to rule out all positives instead.
        if rules.len() <= 64
            && groups.iter().any(|g| !g.literal_only())
            && groups.iter().any(|g| {
                g.pipeline
                    .intersects(ProcessType::ROMANIZE | ProcessType::ROMANIZE_CHAR)
            })
            && let Some(filter) = required_filter(groups, parsed)
        {
            return Self::Filter(Box::new(filter));
        }

        // Rules are sorted by pipeline. A lone Delete pipeline already
        // has a cheaper test for skipping its redundant companion.
        const MAX_IDENTITY_POSTINGS: usize = 512 * 1024;
        if rules[0].process_type == rules[rules.len() - 1].process_type
            || groups.iter().map(|g| g.subscribers.len()).sum::<usize>() > MAX_IDENTITY_POSTINGS
        {
            return Self::Separate;
        }
        let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());
        match Group::build(ProcessType::NONE, (0..rules.len()).collect(), parsed, rules) {
            Ok(group) => Self::Identity(Box::new((bits, group))),
            Err(_) => Self::Separate,
        }
    }

    pub(super) fn heap_bytes(&self) -> usize {
        match self {
            Self::Separate => 0,
            Self::Identity(pair) => size_of_val(&**pair),
            Self::Filter(filter) => filter.heap_bytes(),
        }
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

    use super::{InputPlan, ProcessType as P};
    use crate::SimpleMatcher;

    #[test]
    fn filter_requires_a_witness_in_any_eligible_view() {
        let mut matcher = SimpleMatcher::builder()
            .add_word(P::ROMANIZE_CHAR, 1, "天气|日历")
            .add_word(P::DELETE, 2, "a-b&ab~cancel")
            .add_word(P::NORMALIZE, 1, "ffi&ffi~bad")
            .add_word(P::VARIANT_NORM | P::DELETE | P::NORMALIZE, 4, "臺灣&中國")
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
        let snapshot = |m: &SimpleMatcher, text: &str| {
            let mut words = m
                .process(text)
                .into_iter()
                .map(|r| r.word.into_owned())
                .collect::<Vec<_>>();
            words.sort();
            let first = m
                .find_first_match(text)
                .map(|r| (r.start, r.end, r.result.word.into_owned()));
            (words, first, m.is_match(text))
        };
        let actual = texts.map(|s| snapshot(&matcher, s));
        Arc::get_mut(&mut matcher.compiled).unwrap().input = InputPlan::Separate;
        assert_eq!(actual, texts.map(|s| snapshot(&matcher, s)));
    }
}
