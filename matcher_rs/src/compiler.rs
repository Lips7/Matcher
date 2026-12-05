use std::{
    collections::BTreeMap,
    num::NonZeroUsize,
    ops::{ControlFlow, Range},
};

use crate::{
    RuleMatch,
    search::Index,
    syntax::{self, BuildError, Guard, Segment, UNCONDITIONAL},
    views::ProcessType,
};

pub(crate) struct RuleSpec {
    pub process_type: ProcessType,
    pub id: u32,
    pub expression: String,
}

pub(crate) struct Compiled {
    pub rules: Vec<Rule>,
    pub groups: Vec<Group>,
    literal_exists: bool,
    pub has_shared_facts: bool,
}

pub(crate) struct Rule {
    identity: RuleSpec,
    pub positive: usize,
    pub has_negative: bool,
}

impl Rule {
    pub(crate) fn matching(&self) -> RuleMatch<'_> {
        RuleMatch {
            id: self.identity.id,
            expression: &self.identity.expression,
            process_type: self.identity.process_type,
        }
    }
}

pub(crate) struct Group {
    pub pipeline: ProcessType,
    pub rules: Vec<usize>,
    pub segments: Vec<CompiledSegment>,
    index: Index,
    dispatch: Vec<Range<usize>>,
    subscribers: Vec<Subscriber>,
    fact_slots: Vec<Option<NonZeroUsize>>,
    pub fact_limits: Vec<usize>,
}

pub(crate) struct CompiledSegment {
    pub local_rule: usize,
    pub threshold: usize,
    pub negative: bool,
}

struct Subscriber {
    segment: usize,
    guard: Guard,
}

impl Compiled {
    pub(crate) fn build(specs: Vec<RuleSpec>, direct_evidence: bool) -> Result<Self, BuildError> {
        let mut unique = BTreeMap::new();
        for mut spec in specs {
            let process_type = spec.process_type;
            if process_type.is_empty() || ProcessType::from_bits(process_type.bits()).is_none() {
                return Err(BuildError::InvalidProcessType {
                    id: spec.id,
                    bits: process_type.bits(),
                });
            }
            spec.process_type = process_type.canonical();
            unique.insert((spec.process_type, spec.id), spec);
        }
        if unique.is_empty() {
            return Err(BuildError::NoRules);
        }

        let mut rules = Vec::with_capacity(unique.len());
        let mut parsed = Vec::with_capacity(unique.len());
        let mut pipelines = BTreeMap::<ProcessType, Vec<usize>>::new();
        let mut literal_exists = true;
        for ((process_type, id), spec) in unique {
            let literal_pipeline = process_type.literal_pipeline();
            let segments = syntax::parse(&spec.expression, literal_pipeline)
                .map_err(|reason| BuildError::InvalidRule { id, reason })?;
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
            rules.push(Rule {
                identity: spec,
                positive,
                has_negative,
            });
            parsed.push(segments);
            pipelines.entry(process_type).or_default().push(index);
            if literal_pipeline != process_type {
                pipelines.entry(literal_pipeline).or_default().push(index);
            }
        }
        let groups = pipelines
            .into_iter()
            .map(|(pipeline, rules)| {
                Group::build(pipeline, rules, &parsed, literal_exists, direct_evidence)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let has_shared_facts = groups.iter().any(|group| !group.fact_limits.is_empty());
        Ok(Self {
            rules,
            groups,
            literal_exists,
            has_shared_facts,
        })
    }

    #[inline]
    pub(crate) fn literal_exists(&self, text: &str) -> Option<bool> {
        self.literal_exists.then(|| {
            self.groups
                .iter()
                .any(|group| group.index.is_match_in_view(group.pipeline, text))
        })
    }
}

impl Group {
    fn build(
        pipeline: ProcessType,
        rules: Vec<usize>,
        parsed: &[Vec<Segment>],
        literal_exists: bool,
        direct_evidence: bool,
    ) -> Result<Self, BuildError> {
        let mut segments = Vec::new();
        let mut by_literal = BTreeMap::<&str, Vec<Subscriber>>::new();
        for (local_rule, &global) in rules.iter().enumerate() {
            for segment in &parsed[global] {
                let index = segments.len();
                segments.push(CompiledSegment {
                    local_rule,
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
            let slot = if !direct_evidence
                && postings.len() >= SHARED_FACT_FANOUT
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
            literals.push(literal.to_owned());
            let start = subscribers.len();
            subscribers.extend(postings);
            dispatch.push(start..subscribers.len());
        }
        let index = Index::build(&literals, literal_exists && pipeline.one_stage())
            .map_err(BuildError::SearchIndex)?;
        Ok(Self {
            pipeline,
            rules,
            segments,
            index,
            dispatch,
            subscribers,
            fact_slots,
            fact_limits,
        })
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
        self.index.occurrences(text, |pattern, span| {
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
        })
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
