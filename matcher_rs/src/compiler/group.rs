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
        has_companion: bool,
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
                        canonical_id: (has_companion && !segment.negative)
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
            let token = if pipeline == Transform::ROMANIZE {
                crate::views::RomanizedToken::build(literals[0])
            } else {
                None
            };
            GroupPlan::SingleLiteral(token)
        } else if literal_exists && let Some(plan) = crate::views::Shift::build(pipeline, &literals)
        {
            GroupPlan::Shift(plan)
        } else if literal_exists
            && (pipeline == Transform::DELETE
                || (pipeline == Transform::NORMALIZE && NORMALIZE_ASCII_FOLD_SAFE))
            && index.dfa().is_some()
            && literals.iter().all(|word| word.is_ascii())
        {
            GroupPlan::Stream
        } else if literal_exists {
            GroupPlan::Literals(if pipeline == Transform::ROMANIZE {
                crate::views::RomanizedTokens::build(&literals)
            } else {
                None
            })
        } else if direct_count > rules.len() / 2 {
            GroupPlan::DirectMajority
        } else {
            GroupPlan::Segments
        };
        Ok(Self {
            pipeline,
            has_companion,
            ascii_folded,
            emoji_inert: crate::views::emoji_inert(pipeline, &literals)
                && subscribers.iter().all(|s| s.guard == UNCONDITIONAL),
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
#[path = "../../tests/unit/compiler/group.rs"]
mod tests;
