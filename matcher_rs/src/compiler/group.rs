use std::num::NonZeroUsize;

use super::{CompiledRule, CompiledSegment, Group, GroupPlan, Subscriber};
use crate::{
    MatcherError,
    search::Index,
    syntax::{Segment, UNCONDITIONAL},
    views::{NORMALIZE_ASCII_FOLD_SAFE, Transform},
};

impl Group {
    pub(super) fn build(
        pipeline: Transform,
        rules: Vec<usize>,
        parsed: &[Vec<Segment>],
        rule_meta: &[CompiledRule],
    ) -> Result<Self, MatcherError> {
        let literal_exists = rules
            .iter()
            .all(|&id| crate::syntax::is_direct(&parsed[id]));
        let mut direct_count = 0;
        let mut segments = Vec::new();
        let mut by_literal = Vec::new();
        for (local_rule, &global) in rules.iter().enumerate() {
            let direct = literal_exists || crate::syntax::is_direct(&parsed[global]);
            direct_count += usize::from(direct);
            let canonical_base = rule_meta[global].cross_view_base;
            for (canonical_offset, segment) in parsed[global].iter().enumerate() {
                // Literal plans have exactly one positive segment per rule.
                // Their postings address the local rule directly.
                let index = if literal_exists {
                    local_rule
                } else {
                    segments.len()
                };
                if !literal_exists {
                    segments.push(CompiledSegment {
                        local_rule: super::LocalRuleIndex(local_rule),
                        canonical_id: (!segment.negative)
                            .then(|| {
                                canonical_base.and_then(|base| {
                                    NonZeroUsize::new(base.get() + canonical_offset)
                                        .map(super::CrossViewId)
                                })
                            })
                            .flatten(),
                        threshold: segment.threshold,
                        negative: segment.negative,
                    });
                }
                for alternative in &segment.alternatives {
                    by_literal.push((
                        alternative.literal.as_str(),
                        Subscriber {
                            target: index,
                            guard: alternative.guard,
                            direct,
                        },
                    ));
                }
            }
        }
        // Stable sorting preserves segment order within each literal.
        by_literal.sort_by_key(|&(literal, _)| literal);
        let distinct = by_literal.chunk_by(|a, b| a.0 == b.0).count();
        let mut literals = Vec::with_capacity(distinct);
        let mut dispatch = Vec::with_capacity(distinct);
        let mut subscribers = Vec::with_capacity(by_literal.len());
        let mut fact_slots = Vec::new();
        let mut fact_limits = Vec::new();
        for chunk in by_literal.chunk_by(|a, b| a.0 == b.0) {
            let literal = chunk[0].0;
            let start = subscribers.len();
            subscribers.extend(chunk.iter().map(|&(_, subscriber)| subscriber));
            let postings = &subscribers[start..];
            // An unconditional occurrence counts once toward every listed
            // segment. Every subscriber has reached its own threshold after
            // this many hits, regardless of its other alternatives.
            const SHARED_FACT_FANOUT: usize = 8;
            let slot = if postings.len() >= SHARED_FACT_FANOUT
                && postings.iter().all(|entry| entry.guard == UNCONDITIONAL)
            {
                let limit = if literal_exists {
                    1
                } else {
                    postings
                        .iter()
                        .map(|entry| segments[entry.target].threshold)
                        .max()
                        .unwrap()
                };
                fact_limits.push(limit);
                NonZeroUsize::new(fact_limits.len())
            } else {
                None
            };
            if slot.is_some() || !fact_slots.is_empty() {
                fact_slots.resize(literals.len(), None);
                fact_slots.push(slot);
            }
            literals.push(literal);

            dispatch.push(start..subscribers.len());
        }
        drop(by_literal);
        const GUARDED_FANOUT: usize = 8;
        let guarded_rules = (literals.len() == 1
            && segments.len() == rules.len()
            && subscribers.len() >= GUARDED_FANOUT
            && subscribers
                .iter()
                .any(|subscriber| subscriber.guard != UNCONDITIONAL)
            && segments
                .iter()
                .all(|segment| segment.threshold == 1 && !segment.negative))
        .then(|| {
            let mut guards = vec![0; rules.len()];
            for subscriber in &subscribers {
                guards[segments[subscriber.target].local_rule.0] |= subscriber.guard;
            }
            guards
        });
        let (index, ascii_folded) =
            build_index(pipeline, &literals, &rules, rule_meta, literal_exists)?;
        // Use the speculative path only when most rules can prove a hit
        // directly.
        let plan = if literal_exists && literals.len() == 1 {
            GroupPlan::SingleLiteral
        } else if literal_exists {
            GroupPlan::Literals
        } else if direct_count > rules.len() / 2 {
            GroupPlan::DirectMajority
        } else {
            GroupPlan::Segments
        };
        Ok(Self {
            pipeline,
            ascii_folded,
            rules: rules.into_iter().map(super::RuleIndex).collect(),
            segments,
            index,
            plan,
            dispatch,
            subscribers,
            fact_slots,
            fact_limits,
            guarded_rules,
        })
    }
}

fn build_index(
    pipeline: Transform,
    literals: &[&str],
    rules: &[usize],
    metadata: &[CompiledRule],
    literal_only: bool,
) -> Result<(Index, bool), MatcherError> {
    if pipeline == Transform::NORMALIZE
        && NORMALIZE_ASCII_FOLD_SAFE
        && rules
            .iter()
            .all(|&id| metadata[id].transform == Transform::NORMALIZE)
        && ascii_fold_eligible(literals)
        && let Some(index) = Index::build_ascii_folded(literals)?
    {
        return Ok((index, true));
    }
    let probe = literal_only && literals.len() == 1 && pipeline != Transform::NONE;
    let mut index = Index::build(literals, probe)?;
    if literal_only && pipeline == Transform::NONE {
        index.prepare_first(literals);
    }
    Ok((index, false))
}

fn ascii_fold_eligible(literals: &[&str]) -> bool {
    if literals.len() < 4 {
        return false;
    }
    let mut bytes = 0usize;
    let mut starts = 0u128;
    for literal in literals {
        if !literal.is_ascii()
            || !literal.bytes().any(|byte| byte.is_ascii_alphabetic())
            || literal.bytes().any(|byte| byte.is_ascii_uppercase())
        {
            return false;
        }
        bytes = bytes.saturating_add(literal.len());
        if literals.len() <= 64 && bytes > 512 {
            return false;
        }
        starts |= 1u128 << literal.as_bytes()[0];
    }
    starts.count_ones() >= 4
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Matcher,
        compiler::{Compiled, RuleSpec},
    };

    const WORDS: [&str; 18] = [
        "alpha", "beta", "cat", "delta", "ffi", "gamma", "hotel", "india", "juliet", "kilo",
        "lima", "mango", "november", "omega", "papa", "quebec", "ae", "ss",
    ];

    #[test]
    fn folded_plan_is_narrow_and_preserves_pipeline_identity() {
        let compile = |pipeline, words: &[&str]| {
            Compiled::build(
                words
                    .iter()
                    .enumerate()
                    .map(|(id, word)| RuleSpec {
                        kind: crate::RuleKind::Expression,
                        transform: pipeline,
                        id: id as u32,
                        text: (*word).into(),
                    })
                    .collect(),
            )
            .unwrap()
        };
        let compiled = compile(Transform::NORMALIZE, &WORDS);
        let group = &compiled.groups[0];
        assert!(group.ascii_folded);
        assert_eq!(group.pipeline, Transform::NORMALIZE);
        assert_eq!(group.search_pipeline("ALPHA"), Transform::NONE);
        assert_eq!(group.search_pipeline("ﬃ"), Transform::NORMALIZE);
        assert!(!compile(Transform::NORMALIZE, &WORDS[..2]).groups[0].ascii_folded);
        assert!(!compile(Transform::NORMALIZE, &WORDS[..3]).groups[0].ascii_folded);
        assert!(compile(Transform::NORMALIZE, &WORDS[..4]).groups[0].ascii_folded);
        assert!(!compile(Transform::NORMALIZE, &WORDS[..1]).groups[0].ascii_folded);
        assert!(!compile(Transform::NONE, &WORDS).groups[0].ascii_folded);
        assert!(
            compile(Transform::NORMALIZE | Transform::DELETE, &WORDS)
                .groups
                .iter()
                .all(|group| !group.ascii_folded)
        );
        let shared = (0..16).map(|i| format!("service-{i}")).collect::<Vec<_>>();
        let shared = shared.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(!compile(Transform::NORMALIZE, &shared).groups[0].ascii_folded);
        let mut compound = WORDS.to_vec();
        compound[0] = "alpha&beta";
        assert!(compile(Transform::NORMALIZE, &compound).groups[0].ascii_folded);
        compound[0] = r"\balpha\b~beta";
        assert!(compile(Transform::NORMALIZE, &compound).groups[0].ascii_folded);
    }

    #[test]
    fn folded_ascii_and_unicode_projection_agree_with_literals() {
        let matcher = WORDS
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |builder, (id, word)| {
                builder.add_expression(id as u32, Transform::NORMALIZE, *word)
            })
            .build()
            .unwrap();
        for (text, expected, first) in [
            ("XX ALPHA beta", vec![0, 1], Some((0, 3..8))),
            ("😀 ﬃ BETA", vec![1, 4], Some((4, 5..8))),
            ("😀 Æ ALPHA", vec![0], Some((0, 8..13))),
            ("KILO ẞ", vec![9, 17], Some((9, 0..6))),
            ("nothing here", vec![], None),
        ] {
            let mut ids = matcher.match_ids(text);
            ids.sort_unstable();
            assert_eq!(ids, expected, "{text}");
            assert_eq!(matcher.is_match(text), !expected.is_empty());
            assert_eq!(
                matcher.find(text).map(|hit| (hit.id, hit.start..hit.end)),
                first
            );
            assert_eq!(matcher.find_any(text).is_some(), !expected.is_empty());
            let mut positions: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
            positions.sort_unstable();
            assert_eq!(positions, expected);
        }
    }

    #[test]
    fn folded_medium_dictionaries_keep_unicode_ranges_and_guards() {
        for count in [65, 101, 128] {
            let mut words = ["alpha", "beta", "ffi", "veto"].map(str::to_owned).to_vec();
            words.extend(
                (4..count).map(|i| format!("{}word{i}", char::from(b'a' + (i % 26) as u8))),
            );
            let mut builder = Matcher::builder();
            for (id, word) in words.iter().enumerate() {
                builder = builder.add_expression(id as u32, Transform::NORMALIZE, word.as_str());
            }
            let matcher = builder
                .add_expression(1000, Transform::NORMALIZE, r"\balpha\b~veto")
                .add_expression(1001, Transform::NORMALIZE, "alpha")
                .build()
                .unwrap();
            assert!(matcher.compiled.groups[0].ascii_folded);
            let text = "😀 ﬃ ALPHA";
            let first = matcher.find(text).unwrap();
            assert_eq!((first.id, first.start, first.end), (2, 5, 8));
            let ids = |text| {
                let mut ids: Vec<_> = matcher.match_ids(text);
                ids.sort_unstable();
                ids
            };
            assert_eq!(ids(text), [0, 2, 1000, 1001]);
            assert_eq!(ids("ALPHA veto"), [0, 3, 1001]);
            assert!(matcher.is_match("ＢＥＴＡ"));
            assert!(!matcher.is_match("unrelated"));
        }
    }
}
