//! Construction of group indexes and subscriptions.

use std::num::NonZeroUsize;

use super::{CompiledSegment, Group, Rule, Subscriber};
use crate::{
    MatcherError,
    search::Index,
    syntax::{Segment, UNCONDITIONAL},
    views::{NORMALIZE_ASCII_FOLD_SAFE, ProcessType},
};

impl Group {
    pub(super) fn build(
        pipeline: ProcessType,
        rules: Vec<usize>,
        parsed: &[Vec<Segment>],
        rule_meta: &[Rule],
    ) -> Result<Self, MatcherError> {
        // A complex rule in another view does not require segment counters
        // here. Every posting in this group can point straight to its rule.
        let literal_exists = rules.iter().all(|&id| {
            matches!(&parsed[id][..], [s] if !s.negative && s.threshold == 1 &&
                s.alternatives.iter().all(|t| t.guard == UNCONDITIONAL))
        });
        let mut segments = Vec::new();
        let mut by_literal = Vec::new();
        for (local_rule, &global) in rules.iter().enumerate() {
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
                        local_rule,
                        canonical_id: (!segment.negative)
                            .then(|| {
                                canonical_base.and_then(|base| {
                                    NonZeroUsize::new(base.get() + canonical_offset)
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
            // Leave groups without shared facts free of a second index.
            if slot.is_some() || !fact_slots.is_empty() {
                fact_slots.resize(literals.len(), None);
                fact_slots.push(slot);
            }
            literals.push(literal);

            dispatch.push(start..subscribers.len());
        }
        drop(by_literal);
        // Literal proofs require one unconditional, positive hit per rule.
        // A sole indexed literal therefore proves every subscriber at once.
        let literal_proof = literal_exists && literals.len() == 1;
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
                guards[segments[subscriber.target].local_rule] |= subscriber.guard;
            }
            guards
        });
        let probe = literal_proof && pipeline != ProcessType::NONE;
        let fold_candidate = pipeline == ProcessType::NORMALIZE
            && rules
                .iter()
                .all(|&id| rule_meta[id].process_type == ProcessType::NORMALIZE)
            && NORMALIZE_ASCII_FOLD_SAFE
            && ascii_fold_eligible(&literals);
        let folded = if fold_candidate {
            Index::build_ascii_folded(&literals)?
        } else {
            None
        };
        let ascii_folded = folded.is_some();
        let mut index = match folded {
            Some(index) => index,
            None => Index::build(&literals, probe)?,
        };
        if literal_exists && pipeline == ProcessType::NONE {
            index.prepare_first(&literals);
        }
        Ok(Self {
            pipeline,
            ascii_folded,
            rules,
            segments,
            index,
            literal_proof,
            dispatch,
            subscribers,
            fact_slots,
            fact_limits,
            guarded_rules,
        })
    }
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
        SimpleMatcher,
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
                        process_type: pipeline,
                        id: id as u32,
                        expression: (*word).into(),
                    })
                    .collect(),
            )
            .unwrap()
        };
        let compiled = compile(ProcessType::NORMALIZE, &WORDS);
        let group = &compiled.groups[0];
        assert!(group.ascii_folded);
        assert_eq!(group.pipeline, ProcessType::NORMALIZE);
        assert_eq!(group.search_pipeline("ALPHA"), ProcessType::NONE);
        assert_eq!(group.search_pipeline("ﬃ"), ProcessType::NORMALIZE);
        assert!(!compile(ProcessType::NORMALIZE, &WORDS[..2]).groups[0].ascii_folded);
        assert!(!compile(ProcessType::NORMALIZE, &WORDS[..3]).groups[0].ascii_folded);
        assert!(compile(ProcessType::NORMALIZE, &WORDS[..4]).groups[0].ascii_folded);
        assert!(!compile(ProcessType::NORMALIZE, &WORDS[..1]).groups[0].ascii_folded);
        assert!(!compile(ProcessType::NONE, &WORDS).groups[0].ascii_folded);
        assert!(
            compile(ProcessType::NORMALIZE | ProcessType::DELETE, &WORDS)
                .groups
                .iter()
                .all(|group| !group.ascii_folded)
        );
        let shared = (0..16).map(|i| format!("service-{i}")).collect::<Vec<_>>();
        let shared = shared.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(!compile(ProcessType::NORMALIZE, &shared).groups[0].ascii_folded);
        let mut compound = WORDS.to_vec();
        compound[0] = "alpha&beta";
        assert!(compile(ProcessType::NORMALIZE, &compound).groups[0].ascii_folded);
        compound[0] = r"\balpha\b~beta";
        assert!(compile(ProcessType::NORMALIZE, &compound).groups[0].ascii_folded);
    }

    #[test]
    fn folded_ascii_and_unicode_projection_agree_with_literals() {
        let matcher = WORDS
            .iter()
            .enumerate()
            .fold(SimpleMatcher::builder(), |builder, (id, word)| {
                builder.add_word(ProcessType::NORMALIZE, id as u32, *word)
            })
            .build()
            .unwrap();
        for (text, expected, first) in [
            ("XX ALPHA beta", vec![0, 1], Some((0, 3..8))),
            ("😀 ﬃ BETA", vec![1, 4], Some((4, 5..8))),
            ("😀 Æ ALPHA", vec![0, 16], Some((16, 5..7))),
            ("KILO ẞ", vec![9, 17], Some((9, 0..6))),
            ("nothing here", vec![], None),
        ] {
            let mut ids = matcher
                .process(text)
                .iter()
                .map(|hit| hit.word_id)
                .collect::<Vec<_>>();
            ids.sort_unstable();
            assert_eq!(ids, expected, "{text}");
            assert_eq!(matcher.is_match(text), !expected.is_empty());
            assert_eq!(
                matcher
                    .find_first_match(text)
                    .map(|hit| (hit.result.word_id, hit.start..hit.end)),
                first
            );
            assert_eq!(matcher.find_match(text).is_some(), !expected.is_empty());
            let mut callbacks = Vec::new();
            matcher.for_each_match(text, |hit| {
                callbacks.push(hit.word_id);
                false
            });
            callbacks.sort_unstable();
            assert_eq!(callbacks, expected);
        }
    }

    #[test]
    fn folded_medium_dictionaries_keep_unicode_ranges_and_guards() {
        for count in [65, 101, 128] {
            let mut words = ["alpha", "beta", "ffi", "veto"].map(str::to_owned).to_vec();
            words.extend(
                (4..count).map(|i| format!("{}word{i}", char::from(b'a' + (i % 26) as u8))),
            );
            let mut builder = SimpleMatcher::builder();
            for (id, word) in words.iter().enumerate() {
                builder = builder.add_word(ProcessType::NORMALIZE, id as u32, word.as_str());
            }
            let matcher = builder
                .add_word(ProcessType::NORMALIZE, 1000, r"\balpha\b~veto")
                .add_word(ProcessType::NORMALIZE, 1001, "alpha")
                .build()
                .unwrap();
            assert!(matcher.compiled.groups[0].ascii_folded);
            let text = "😀 ﬃ ALPHA";
            let first = matcher.find_first_match(text).unwrap();
            assert_eq!((first.result.word_id, first.start, first.end), (2, 5, 8));
            let ids = |text| {
                let mut ids: Vec<_> = matcher.process(text).iter().map(|r| r.word_id).collect();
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
