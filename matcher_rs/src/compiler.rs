use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    num::NonZeroUsize,
    ops::{ControlFlow, Range},
};

use crate::{
    MatcherError, SimpleResult,
    search::{Index, SearchBackend},
    syntax::{self, Guard, Segment, UNCONDITIONAL},
    views::ProcessType,
};

pub(crate) struct RuleSpec {
    pub process_type: ProcessType,
    pub id: u32,
    pub expression: String,
}

#[derive(Default)]
pub(crate) struct CompileOptions {
    pub direct_evidence: bool,
    pub backend: SearchBackend,
    pub shared_index: bool,
    pub intern_indexes: bool,
    pub literal_proofs: LiteralProofs,
    pub literal_queries: bool,
    pub position_plan: PositionPlan,
    pub production_routes: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(not(feature = "_bench"), allow(dead_code))]
pub(crate) enum PositionPlan {
    #[default]
    General,
    Full,
    Prefix,
    Resume,
}

#[derive(Default)]
#[cfg_attr(not(feature = "_bench"), allow(dead_code))]
pub(crate) enum LiteralProofs {
    #[default]
    Fixed,
    Always,
    Adaptive,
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
    pub indexes: Vec<Index>,
    existence_plan: ExistencePlan,
    pub has_shared_facts: bool,
    pub literal_queries: bool,
    pub position_plan: PositionPlan,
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
    pub index: usize,
    literal_proof: LiteralProof,
    shared_pattern_ids: Vec<usize>,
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
    pub(crate) fn uses_literal_queries(&self, _: &str) -> bool {
        self.literal_queries
    }

    pub(crate) fn build(
        specs: Vec<RuleSpec>,
        mut options: CompileOptions,
    ) -> Result<Self, MatcherError> {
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
        if options.literal_queries
            && literal_exists
            && options.position_plan == PositionPlan::Resume
            && matches!(options.literal_proofs, LiteralProofs::Fixed)
            && !fixed_single_normalize
        {
            options.literal_proofs = LiteralProofs::Adaptive;
        }
        let mut indexes = Vec::new();
        let shared_literals: Vec<_> = if options.shared_index && pipelines.len() > 1 {
            parsed
                .iter()
                .flatten()
                .flat_map(|segment| &segment.alternatives)
                .map(|term| term.literal.as_str())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        } else {
            Vec::new()
        };
        if !shared_literals.is_empty() {
            indexes.push(Index::build(
                &shared_literals,
                false,
                options.backend,
                false,
            )?);
        }
        let mut groups = Vec::with_capacity(pipelines.len());
        let intern = options.intern_indexes && pipelines.len() > 1;
        let mut index_by_literals = BTreeMap::new();
        for (pipeline, group_rules) in pipelines {
            let (mut group, literals) =
                Group::build(pipeline, group_rules, &parsed, &rules, &options);
            if shared_literals.is_empty() {
                let single_literal = literals.len() == 1
                    && (literal_exists || group.literal_proof != LiteralProof::Evaluate);
                let fused_probe = options.production_routes
                    && literal_exists
                    && group.literal_proof == LiteralProof::Direct
                    && group.dispatch.len() == 1
                    && pipeline.bits().count_ones() > 1;
                let probe = single_literal && (pipeline.one_stage() || fused_probe);
                group.index = if intern {
                    match index_by_literals.entry((literals, probe)) {
                        Entry::Occupied(entry) => *entry.get(),
                        Entry::Vacant(entry) => {
                            let index = indexes.len();
                            indexes.push(Index::build(
                                &entry.key().0,
                                probe,
                                options.backend,
                                false,
                            )?);
                            entry.insert(index);
                            index
                        }
                    }
                } else {
                    let index = indexes.len();
                    indexes.push(Index::build(
                        &literals,
                        probe,
                        options.backend,
                        options.production_routes,
                    )?);
                    index
                };
            } else if literals.len() != shared_literals.len() {
                group.shared_pattern_ids = literals
                    .iter()
                    .map(|literal| {
                        shared_literals
                            .binary_search(literal)
                            .expect("group literal is in shared index")
                    })
                    .collect();
            }
            groups.push(group);
        }
        let has_shared_facts = groups.iter().any(|group| !group.fact_limits.is_empty());
        let original_literal_exists = options.production_routes
            && groups.len() == 1
            && groups[0].pipeline == ProcessType::NONE
            && groups[0].dispatch.len() == 1
            && groups[0].shared_pattern_ids.is_empty()
            && (literal_exists
                || groups[0]
                    .guarded_rules
                    .as_ref()
                    .is_some_and(|guards| guards.contains(&UNCONDITIONAL)));
        let existence_plan = if original_literal_exists {
            ExistencePlan::OriginalLiteral
        } else if !literal_exists {
            ExistencePlan::General
        } else if options.production_routes
            && shared_literals.is_empty()
            && groups.iter().any(|group| {
                group.dispatch.len() == 1
                    && group.literal_proof == LiteralProof::Direct
                    && group.shared_pattern_ids.is_empty()
                    && group.pipeline.bits().count_ones() > 1
            })
        {
            ExistencePlan::FusedViews
        } else {
            ExistencePlan::Views
        };
        Ok(Self {
            rules,
            groups,
            indexes,
            existence_plan,
            has_shared_facts,
            literal_queries: options.literal_queries && literal_exists && !fixed_single_normalize,
            position_plan: if literal_exists {
                options.position_plan
            } else {
                PositionPlan::General
            },
        })
    }

    pub(crate) fn index_heap_bytes(&self) -> usize {
        self.indexes.capacity() * size_of::<Index>()
            + self.indexes.iter().map(Index::heap_bytes).sum::<usize>()
            + self
                .groups
                .iter()
                .map(|group| group.shared_pattern_ids.capacity() * size_of::<usize>())
                .sum::<usize>()
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        self.index_heap_bytes()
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
            ExistencePlan::OriginalLiteral => Some(self.indexes[0].is_match(text)),
            ExistencePlan::Views => Some(self.exists_in_views::<false>(text)),
            ExistencePlan::FusedViews => Some(self.exists_in_views::<true>(text)),
        }
    }

    fn exists_in_views<const FUSED: bool>(&self, text: &str) -> bool {
        self.groups.iter().any(|group| {
            let index = &self.indexes[group.index];
            if FUSED
                && group.dispatch.len() == 1
                && group.literal_proof == LiteralProof::Direct
                && group.shared_pattern_ids.is_empty()
                && group.pipeline.bits().count_ones() > 1
            {
                return index.is_match_in_fused_view(group.pipeline, text);
            }
            if group.pipeline == ProcessType::DELETE
                && text.len() > 64
                && group.single_literal_proof(text.len())
            {
                index.is_match_in_delete_view(text)
            } else if group.shared_pattern_ids.is_empty() {
                index.is_match_in_view(group.pipeline, text)
            } else {
                let view = group.pipeline.apply(text);
                index
                    .occurrences(&view, |pattern, _| {
                        match group.shared_pattern_ids.binary_search(&pattern) {
                            Ok(_) => ControlFlow::Break(()),
                            Err(_) => ControlFlow::Continue(()),
                        }
                    })
                    .is_break()
            }
        })
    }
}

impl Group {
    fn build<'a>(
        pipeline: ProcessType,
        rules: Vec<usize>,
        parsed: &'a [Vec<Segment>],
        rule_meta: &[Rule],
        options: &CompileOptions,
    ) -> (Self, Vec<&'a str>) {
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
            let slot = if !options.direct_evidence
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
            literals.push(literal);
            let start = subscribers.len();
            subscribers.extend(postings);
            dispatch.push(start..subscribers.len());
        }
        let literal_proof = if matches!(options.literal_proofs, LiteralProofs::Fixed)
            || literals.len() != 1
            || segments.len() != rules.len()
            || segments
                .iter()
                .any(|segment| segment.threshold != 1 || segment.negative)
            || subscribers.iter().any(|entry| entry.guard != UNCONDITIONAL)
        {
            LiteralProof::Evaluate
        } else if matches!(options.literal_proofs, LiteralProofs::Adaptive)
            && pipeline == ProcessType::NONE
            && rules.len() == 1
        {
            LiteralProof::ShortInput
        } else {
            LiteralProof::Direct
        };
        const GUARDED_FANOUT: usize = 8;
        let guarded_rules = (options.production_routes
            && literals.len() == 1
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
        (
            Self {
                pipeline,
                rules,
                segments,
                index: 0,
                literal_proof,
                shared_pattern_ids: Vec::new(),
                dispatch,
                subscribers,
                fact_slots,
                fact_limits,
                guarded_rules,
            },
            literals,
        )
    }

    /// Every rule needs exactly one unconditional occurrence of the sole
    /// literal in this index.
    #[inline]
    pub(crate) fn positional_literal_proof(&self) -> bool {
        self.shared_pattern_ids.is_empty()
            && matches!(
                self.literal_proof,
                LiteralProof::ShortInput | LiteralProof::Direct
            )
    }

    #[inline]
    pub(crate) fn single_literal_proof(&self, input_len: usize) -> bool {
        self.shared_pattern_ids.is_empty()
            && match self.literal_proof {
                LiteralProof::Evaluate => false,
                LiteralProof::ShortInput => input_len <= 64,
                LiteralProof::Direct => true,
            }
    }

    pub(crate) fn guarded_single_literal(&self) -> Option<&[Guard]> {
        self.guarded_rules.as_deref()
    }

    pub(crate) fn observed_guard_classes(&self, index: &Index, text: &str) -> Guard {
        let mut classes = 0;
        let _ = index.occurrences(text, |_, span| {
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
        index: &Index,
        text: &str,
        mut on_hit: impl FnMut(LiteralHit<'_>, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut visit = |pattern: usize, span| {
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
        if self.shared_pattern_ids.is_empty() {
            index.occurrences(text, visit)
        } else {
            index.occurrences(text, |pattern, span| {
                match self.shared_pattern_ids.binary_search(&pattern) {
                    Ok(local) => visit(local, span),
                    Err(_) => ControlFlow::Continue(()),
                }
            })
        }
    }

    #[inline]
    pub(crate) fn visit<B>(
        &self,
        index: &Index,
        text: &str,
        on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<false, B>(index, text, |_, _| false, on_occurrence)
    }

    #[inline]
    pub(crate) fn visit_facts<B>(
        &self,
        index: &Index,
        text: &str,
        skip: impl FnMut(usize, usize) -> bool,
        on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<true, B>(index, text, skip, on_occurrence)
    }

    #[inline]
    fn visit_inner<const FACTS: bool, B>(
        &self,
        index: &Index,
        text: &str,
        mut skip: impl FnMut(usize, usize) -> bool,
        mut on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut visit = |pattern: usize, span: Range<usize>| {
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
        if self.shared_pattern_ids.is_empty() {
            index.occurrences(text, visit)
        } else {
            index.occurrences(text, |global, span| {
                match self.shared_pattern_ids.binary_search(&global) {
                    Ok(local) => visit(local, span),
                    Err(_) => ControlFlow::Continue(()),
                }
            })
        }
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
    use super::{CompileOptions, Compiled, ExistencePlan, RuleSpec};
    use crate::views::ProcessType;

    fn existence_plan(
        process_type: ProcessType,
        expression: &str,
        production_routes: bool,
    ) -> ExistencePlan {
        Compiled::build(
            vec![RuleSpec {
                process_type,
                id: 1,
                expression: expression.into(),
            }],
            CompileOptions {
                production_routes,
                literal_queries: production_routes,
                position_plan: if production_routes {
                    super::PositionPlan::Resume
                } else {
                    super::PositionPlan::General
                },
                ..CompileOptions::default()
            },
        )
        .unwrap()
        .existence_plan
    }

    #[test]
    fn original_literal_existence_route_is_narrowly_eligible() {
        assert!(matches!(
            existence_plan(ProcessType::NONE, "needle", true),
            ExistencePlan::OriginalLiteral
        ));
        assert!(matches!(
            existence_plan(ProcessType::NONE, "needle", false),
            ExistencePlan::Views
        ));
        assert!(matches!(
            existence_plan(ProcessType::NORMALIZE, "needle", true),
            ExistencePlan::Views
        ));
        assert!(matches!(
            existence_plan(
                ProcessType::VARIANT_NORM | ProcessType::ROMANIZE,
                "needle",
                true
            ),
            ExistencePlan::FusedViews
        ));
        assert!(matches!(
            existence_plan(
                ProcessType::VARIANT_NORM | ProcessType::ROMANIZE,
                "needle",
                false
            ),
            ExistencePlan::Views
        ));
        assert!(matches!(
            existence_plan(ProcessType::NONE, r"\bneedle\b", true),
            ExistencePlan::General
        ));
        assert!(matches!(
            existence_plan(ProcessType::NONE, "needle&end", true),
            ExistencePlan::General
        ));
    }
}
