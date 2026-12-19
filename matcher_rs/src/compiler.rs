use std::{
    borrow::Cow,
    collections::BTreeMap,
    num::NonZeroUsize,
    ops::{ControlFlow, Range},
};

use crate::{
    MatcherError, SimpleResult,
    search::Index,
    syntax::{self, Guard, Segment, UNCONDITIONAL},
    views::ProcessType,
};

pub(crate) struct RuleSpec {
    pub process_type: ProcessType,
    pub id: u32,
    pub expression: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LiteralProof {
    Evaluate,
    ShortInput,
    Direct,
}

#[derive(Clone, Copy)]
enum ExistencePlan {
    General,
    OriginalLiteral,
    Views,
    FusedViews,
}

pub(crate) struct Compiled {
    pub rules: Vec<Rule>,
    pub groups: Vec<Group>,
    existence_plan: ExistencePlan,
    pub has_shared_facts: bool,
    pub literal_queries: bool,
}

pub(crate) struct Rule {
    identity: RuleSpec,
    pub positive: usize,
    pub has_negative: bool,
    pub cross_view_base: Option<NonZeroUsize>,
}

impl Rule {
    pub(crate) fn matching(&self) -> SimpleResult<'_> {
        SimpleResult {
            word_id: self.identity.id,
            word: Cow::Borrowed(&self.identity.expression),
        }
    }
    pub(crate) fn position_key(&self) -> (u8, u32) {
        (self.identity.process_type.bits(), self.identity.id)
    }
}

pub(crate) struct Group {
    pub pipeline: ProcessType,
    pub rules: Vec<usize>,
    pub segments: Vec<CompiledSegment>,
    pub index: Index,
    literal_proof: LiteralProof,
    dispatch: Vec<Range<usize>>,
    subscribers: Vec<Subscriber>,
    fact_slots: Vec<Option<NonZeroUsize>>,
    pub fact_limits: Vec<usize>,
    guarded_rules: Option<Vec<Guard>>,
}

pub(crate) struct CompiledSegment {
    pub local_rule: usize,
    pub canonical_id: Option<NonZeroUsize>,
    pub threshold: usize,
    pub negative: bool,
}

struct Subscriber {
    segment: usize,
    guard: Guard,
}

pub(crate) const ALL_GUARDS_ACCEPT_CLASS: Guard = 1 << 3;

/// All rules in the postings are proven by this one literal occurrence.
pub(crate) struct LiteralHit<'a> {
    group: &'a Group,
    subscribers: &'a [Subscriber],
    pub fact: Option<usize>,
}

impl LiteralHit<'_> {
    pub(crate) fn rules(&self) -> impl Iterator<Item = usize> + '_ {
        self.subscribers.iter().map(|posting| {
            let local = self.group.segments[posting.segment].local_rule;
            self.group.rules[local]
        })
    }
}

impl Compiled {
    pub(crate) fn build(specs: Vec<RuleSpec>) -> Result<Self, MatcherError> {
        let mut unique = BTreeMap::new();
        for mut spec in specs {
            let process_type = spec.process_type;
            if process_type.is_empty() || ProcessType::from_bits(process_type.bits()).is_none() {
                return Err(MatcherError::InvalidProcessType {
                    bits: process_type.bits(),
                });
            }
            spec.process_type = process_type.canonical();
            unique.insert((spec.process_type, spec.id), spec);
        }
        if unique.is_empty() {
            return Err(MatcherError::EmptyPatterns);
        }

        let mut rules = Vec::with_capacity(unique.len());
        let mut parsed = Vec::with_capacity(unique.len());
        let mut pipelines = BTreeMap::<ProcessType, Vec<usize>>::new();
        let mut literal_exists = true;
        let mut cross_view_segment_id = 1usize;
        for ((process_type, id), spec) in unique {
            let literal_pipeline = process_type.literal_pipeline();
            let segments = syntax::parse(&spec.expression, literal_pipeline)
                .map_err(|reason| MatcherError::InvalidRule { id, reason })?;
            literal_exists &= segments.len() == 1
                && segments[0].threshold == 1
                && segments[0]
                    .alternatives
                    .iter()
                    .all(|term| term.guard == UNCONDITIONAL);
            let index = rules.len();
            let positive = segments
                .iter()
                .take_while(|segment| !segment.negative)
                .count();
            let has_negative = positive < segments.len();
            let cross_view_segments = literal_pipeline != process_type && positive > 1;
            let cross_view_base =
                cross_view_segments.then(|| NonZeroUsize::new(cross_view_segment_id).unwrap());
            if cross_view_segments {
                cross_view_segment_id += positive;
            }
            rules.push(Rule {
                identity: spec,
                positive,
                has_negative,
                cross_view_base,
            });
            parsed.push(segments);
            pipelines.entry(process_type).or_default().push(index);
            if literal_pipeline != process_type {
                pipelines.entry(literal_pipeline).or_default().push(index);
            }
        }
        let fixed_single_normalize = literal_exists
            && rules.len() == 1
            && rules[0].identity.process_type == ProcessType::NORMALIZE
            && parsed[0][0].alternatives.len() == 1;
        let adaptive_proofs = literal_exists && !fixed_single_normalize;
        let mut groups = Vec::with_capacity(pipelines.len());
        for (pipeline, group_rules) in pipelines {
            groups.push(Group::build(
                pipeline,
                group_rules,
                &parsed,
                &rules,
                adaptive_proofs,
                literal_exists,
            )?);
        }
        let has_shared_facts = groups.iter().any(|group| !group.fact_limits.is_empty());
        let original_literal_exists = groups.len() == 1
            && groups[0].pipeline == ProcessType::NONE
            && groups[0].dispatch.len() == 1
            && (literal_exists
                || groups[0]
                    .guarded_rules
                    .as_ref()
                    .is_some_and(|guards| guards.contains(&UNCONDITIONAL)));
        let existence_plan = if original_literal_exists {
            ExistencePlan::OriginalLiteral
        } else if !literal_exists {
            ExistencePlan::General
        } else if groups.iter().any(|group| {
            group.dispatch.len() == 1
                && group.literal_proof == LiteralProof::Direct
                && group.pipeline.bits().count_ones() > 1
        }) {
            ExistencePlan::FusedViews
        } else {
            ExistencePlan::Views
        };
        Ok(Self {
            rules,
            groups,
            existence_plan,
            has_shared_facts,
            literal_queries: literal_exists && !fixed_single_normalize,
        })
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        self.groups
            .iter()
            .map(|group| group.index.heap_bytes())
            .sum::<usize>()
            + self.rules.capacity() * size_of::<Rule>()
            + self
                .rules
                .iter()
                .map(|rule| rule.identity.expression.capacity())
                .sum::<usize>()
            + self.groups.capacity() * size_of::<Group>()
            + self
                .groups
                .iter()
                .map(|group| {
                    group.rules.capacity() * size_of::<usize>()
                        + group.segments.capacity() * size_of::<CompiledSegment>()
                        + group.dispatch.capacity() * size_of::<Range<usize>>()
                        + group.subscribers.capacity() * size_of::<Subscriber>()
                        + group.fact_slots.capacity() * size_of::<Option<NonZeroUsize>>()
                        + group.fact_limits.capacity() * size_of::<usize>()
                        + group
                            .guarded_rules
                            .as_ref()
                            .map_or(0, |guards| guards.capacity() * size_of::<Guard>())
                })
                .sum::<usize>()
    }

    #[inline]
    pub(crate) fn literal_exists(&self, text: &str) -> Option<bool> {
        match self.existence_plan {
            ExistencePlan::General => None,
            ExistencePlan::OriginalLiteral => Some(self.groups[0].index.is_match(text)),
            ExistencePlan::Views => Some(self.exists_in_views::<false>(text)),
            ExistencePlan::FusedViews => Some(self.exists_in_views::<true>(text)),
        }
    }

    fn exists_in_views<const FUSED: bool>(&self, text: &str) -> bool {
        self.groups.iter().any(|group| {
            let index = &group.index;
            if FUSED
                && group.dispatch.len() == 1
                && group.literal_proof == LiteralProof::Direct
                && group.pipeline.bits().count_ones() > 1
            {
                return index.is_match_in_fused_view(group.pipeline, text);
            }
            if group.pipeline == ProcessType::DELETE
                && text.len() > 64
                && group.single_literal_proof(text.len())
            {
                index.is_match_in_delete_view(text)
            } else {
                index.is_match_in_view(group.pipeline, text)
            }
        })
    }
}

impl Group {
    fn build(
        pipeline: ProcessType,
        rules: Vec<usize>,
        parsed: &[Vec<Segment>],
        rule_meta: &[Rule],
        adaptive_proofs: bool,
        literal_exists: bool,
    ) -> Result<Self, MatcherError> {
        let mut segments = Vec::new();
        let mut by_literal = BTreeMap::<&str, Vec<Subscriber>>::new();
        for (local_rule, &global) in rules.iter().enumerate() {
            let canonical_base = rule_meta[global].cross_view_base;
            for (canonical_offset, segment) in parsed[global].iter().enumerate() {
                let index = segments.len();
                segments.push(CompiledSegment {
                    local_rule,
                    canonical_id: (!segment.negative)
                        .then(|| {
                            canonical_base
                                .and_then(|base| NonZeroUsize::new(base.get() + canonical_offset))
                        })
                        .flatten(),
                    threshold: segment.threshold,
                    negative: segment.negative,
                });
                for alternative in &segment.alternatives {
                    by_literal
                        .entry(&alternative.literal)
                        .or_default()
                        .push(Subscriber {
                            segment: index,
                            guard: alternative.guard,
                        });
                }
            }
        }
        let mut literals = Vec::with_capacity(by_literal.len());
        let mut dispatch = Vec::with_capacity(by_literal.len());
        let mut subscribers = Vec::new();
        let mut fact_slots = Vec::new();
        let mut fact_limits = Vec::new();
        for (literal, postings) in by_literal {
            // An unconditional occurrence counts once toward every listed
            // segment. Every subscriber has reached its own threshold after
            // this many hits, regardless of its other alternatives.
            const SHARED_FACT_FANOUT: usize = 8;
            let slot = if postings.len() >= SHARED_FACT_FANOUT
                && postings.iter().all(|entry| entry.guard == UNCONDITIONAL)
            {
                let limit = postings
                    .iter()
                    .map(|entry| segments[entry.segment].threshold)
                    .max()
                    .unwrap();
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
            let start = subscribers.len();
            subscribers.extend(postings);
            dispatch.push(start..subscribers.len());
        }
        let literal_proof = if !adaptive_proofs
            || literals.len() != 1
            || segments.len() != rules.len()
            || segments
                .iter()
                .any(|segment| segment.threshold != 1 || segment.negative)
            || subscribers.iter().any(|entry| entry.guard != UNCONDITIONAL)
        {
            LiteralProof::Evaluate
        } else if pipeline == ProcessType::NONE && rules.len() == 1 {
            LiteralProof::ShortInput
        } else {
            LiteralProof::Direct
        };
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
                guards[segments[subscriber.segment].local_rule] |= subscriber.guard;
            }
            guards
        });
        let single_literal =
            literals.len() == 1 && (literal_exists || literal_proof != LiteralProof::Evaluate);
        let fused_probe = literal_exists
            && literal_proof == LiteralProof::Direct
            && dispatch.len() == 1
            && pipeline.bits().count_ones() > 1;
        let probe = single_literal && (pipeline.one_stage() || fused_probe);
        let index = Index::build(&literals, probe)?;
        Ok(Self {
            pipeline,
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

    /// Every rule needs exactly one unconditional occurrence of the sole
    /// literal in this index.
    #[inline]
    pub(crate) fn positional_literal_proof(&self) -> bool {
        matches!(
            self.literal_proof,
            LiteralProof::ShortInput | LiteralProof::Direct
        )
    }

    #[inline]
    pub(crate) fn single_literal_proof(&self, input_len: usize) -> bool {
        match self.literal_proof {
            LiteralProof::Evaluate => false,
            LiteralProof::ShortInput => input_len <= 64,
            LiteralProof::Direct => true,
        }
    }

    pub(crate) fn guarded_single_literal(&self) -> Option<&[Guard]> {
        self.guarded_rules.as_deref()
    }

    pub(crate) fn observed_guard_classes(&self, text: &str) -> Guard {
        let mut classes = 0;
        let _ = self.index.occurrences(text, |_, span| {
            classes |= check_boundaries(text.as_bytes(), &span);
            if classes & ALL_GUARDS_ACCEPT_CLASS != 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        classes
    }

    /// Enumerate exact hits without applying guards. The compiler must
    /// prove that all subscribers have one unconditional positive segment.
    #[inline]
    pub(crate) fn visit_literal_hits<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(LiteralHit<'_>, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let visit = |pattern: usize, span| {
            let fact = self
                .fact_slots
                .get(pattern)
                .copied()
                .flatten()
                .map(|id| id.get() - 1);
            on_hit(
                LiteralHit {
                    group: self,
                    subscribers: &self.subscribers[self.dispatch[pattern].clone()],
                    fact,
                },
                span,
            )
        };
        self.index.occurrences(text, visit)
    }

    #[inline]
    pub(crate) fn visit<B>(
        &self,
        text: &str,
        on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<false, B>(text, |_, _| false, on_occurrence)
    }

    #[inline]
    pub(crate) fn visit_facts<B>(
        &self,
        text: &str,
        skip: impl FnMut(usize, usize) -> bool,
        on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<true, B>(text, skip, on_occurrence)
    }

    #[inline]
    fn visit_inner<const FACTS: bool, B>(
        &self,
        text: &str,
        mut skip: impl FnMut(usize, usize) -> bool,
        mut on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let visit = |pattern: usize, span: Range<usize>| {
            if FACTS
                && let Some(Some(slot)) = self.fact_slots.get(pattern)
                && skip(slot.get() - 1, self.fact_limits[slot.get() - 1])
            {
                return ControlFlow::Continue(());
            }
            let mut boundary = None;
            for target in &self.subscribers[self.dispatch[pattern].clone()] {
                if target.guard == UNCONDITIONAL
                    || target.guard
                        & *boundary.get_or_insert_with(|| check_boundaries(text.as_bytes(), &span))
                        != 0
                {
                    on_occurrence(target.segment, &span)?;
                }
            }
            ControlFlow::Continue(())
        };
        self.index.occurrences(text, visit)
    }
}

#[inline]
fn word(byte: u8) -> bool {
    byte >= 128 || byte.is_ascii_alphanumeric() || byte == b'_'
}

#[inline]
fn check_boundaries(text: &[u8], span: &Range<usize>) -> Guard {
    let left = span.start == 0 || !word(text[span.start - 1]) || !word(text[span.start]);
    let right = span.end == text.len() || !word(text[span.end - 1]) || !word(text[span.end]);
    1 << (u8::from(left) | (u8::from(right) << 1))
}

#[cfg(test)]
mod tests {
    use super::{Compiled, ExistencePlan, RuleSpec};
    use crate::views::ProcessType;

    fn existence_plan(process_type: ProcessType, expression: &str) -> ExistencePlan {
        Compiled::build(vec![RuleSpec {
            process_type,
            id: 1,
            expression: expression.into(),
        }])
        .unwrap()
        .existence_plan
    }

    #[test]
    fn original_literal_existence_route_is_narrowly_eligible() {
        assert!(matches!(
            existence_plan(ProcessType::NONE, "needle"),
            ExistencePlan::OriginalLiteral
        ));
        assert!(matches!(
            existence_plan(ProcessType::NORMALIZE, "needle"),
            ExistencePlan::Views
        ));
        assert!(matches!(
            existence_plan(ProcessType::VARIANT_NORM | ProcessType::ROMANIZE, "needle"),
            ExistencePlan::FusedViews
        ));
        assert!(matches!(
            existence_plan(ProcessType::NONE, r"\bneedle\b"),
            ExistencePlan::General
        ));
        assert!(matches!(
            existence_plan(ProcessType::NONE, "needle&end"),
            ExistencePlan::General
        ));
    }
}
