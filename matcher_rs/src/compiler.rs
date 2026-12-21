mod anchors;
mod dispatch;
mod group;
mod input;
mod masked;
mod plain;
mod plan;
#[cfg(feature = "serde")]
mod table;

use std::{borrow::Cow, collections::BTreeMap, num::NonZeroUsize, ops::Range};

pub(crate) use anchors::AnchorPlan;
use input::InputPlan;
pub(crate) use masked::RuleMasks;
pub(crate) use plain::PackedRules;
use plan::{EvaluationPlan, ExistencePlan};

use crate::{
    MatcherError, RuleId,
    search::Index,
    syntax::{self, Guard},
    views::Transform,
};

pub(crate) struct RuleSpec<'a> {
    pub transform: Transform,
    pub id: u32,
    pub expression: Cow<'a, str>,
}

pub(crate) struct Compiled {
    rules: RuleStore,
    by_id: Box<[u32]>,
    input: InputPlan,
    pub groups: Vec<Group>,
    existence_plan: ExistencePlan,
    pub has_shared_facts: bool,
    evaluation_plan: EvaluationPlan,
    pub shared_prefixes: crate::views::SharedPrefixes,
}

enum RuleStore {
    General(Vec<CompiledRule>),
    Plain(plain::PackedRules),
}

pub(crate) struct CompiledRule {
    transform: Transform,
    id: u32,
    expression: Box<str>,
    pub positive: usize,
    pub has_negative: bool,
    pub cross_view_base: Option<NonZeroUsize>,
}

impl CompiledRule {
    #[inline]
    pub(crate) fn id(&self) -> RuleId {
        self.id
    }
    pub(crate) fn position_key(&self) -> (u16, u32) {
        (self.transform.bits(), self.id)
    }
}

pub(crate) struct Group {
    pub pipeline: Transform,
    ascii_folded: bool,
    pub rules: Vec<usize>,
    pub segments: Vec<CompiledSegment>,
    pub index: Index,
    plan: GroupPlan,
    dispatch: Vec<Range<usize>>,
    subscribers: Vec<Subscriber>,
    fact_slots: Vec<Option<NonZeroUsize>>,
    pub fact_limits: Vec<usize>,
    guarded_rules: Option<Vec<Guard>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupPlan {
    Packed,
    Literals,
    SingleLiteral,
    Segments,
    DirectMajority,
}

pub(crate) struct CompiledSegment {
    pub local_rule: usize,
    pub canonical_id: Option<NonZeroUsize>,
    pub threshold: usize,
    pub negative: bool,
}

#[derive(Clone, Copy)]
struct Subscriber {
    // Local rule in literal plans, segment index in segment plans.
    target: usize,
    guard: Guard,
    // An unconditional hit proves the entire rule, including OR alternatives.
    direct: bool,
}

pub(crate) struct LiteralHit<'a> {
    group: &'a Group,
    subscribers: &'a [Subscriber],
    pub fact: Option<usize>,
}

impl Group {
    #[cfg(feature = "diagnostics")]
    fn heap_bytes(&self) -> usize {
        self.index.heap_bytes()
            + self.rules.capacity() * size_of::<usize>()
            + self.segments.capacity() * size_of::<CompiledSegment>()
            + self.dispatch.capacity() * size_of::<Range<usize>>()
            + self.subscribers.capacity() * size_of::<Subscriber>()
            + self.fact_slots.capacity() * size_of::<Option<NonZeroUsize>>()
            + self.fact_limits.capacity() * size_of::<usize>()
            + self
                .guarded_rules
                .as_ref()
                .map_or(0, |guards| guards.capacity() * size_of::<Guard>())
    }
}

impl Compiled {
    pub(crate) fn build(mut specs: Vec<RuleSpec<'_>>) -> Result<Self, MatcherError> {
        specs.sort_unstable_by_key(|s| s.id);
        if let Some(pair) = specs.windows(2).find(|pair| pair[0].id == pair[1].id) {
            return Err(MatcherError::DuplicateId { id: pair[0].id });
        }
        let mut compiled = Self::compile(specs)?;
        // Distinct u32 IDs bound the greatest dense rule index to u32::MAX.
        let mut order: Vec<_> = (0..compiled.rule_count()).map(|i| i as u32).collect();
        // A single general bucket is already ordered by ID.
        if !matches!(&compiled.rules, RuleStore::General(rules)
            if rules.first().unwrap().transform == rules.last().unwrap().transform)
        {
            order.sort_unstable_by_key(|&i| compiled.id_at(i as usize));
        }
        compiled.by_id = order.into_boxed_slice();
        Ok(compiled)
    }

    fn id_at(&self, index: usize) -> RuleId {
        match &self.rules {
            RuleStore::Plain(p) => p.id(index),
            RuleStore::General(rules) => rules[index].id,
        }
    }

    pub(crate) fn rule(&self, id: RuleId) -> Option<crate::Rule<'_>> {
        let at = self
            .by_id
            .binary_search_by_key(&id, |&i| self.id_at(i as usize))
            .ok()?;
        Some(self.rule_at(self.by_id[at] as usize))
    }

    #[cfg(any(feature = "serde", test))]
    fn rules(&self) -> impl ExactSizeIterator<Item = crate::Rule<'_>> + Clone {
        self.by_id.iter().map(|&i| self.rule_at(i as usize))
    }

    fn rule_at(&self, index: usize) -> crate::Rule<'_> {
        match &self.rules {
            RuleStore::Plain(p) => p.rule(index),
            RuleStore::General(rules) => {
                let rule = &rules[index];
                crate::Rule {
                    id: rule.id,
                    transform: rule.transform,
                    expression: &rule.expression,
                }
            }
        }
    }

    fn compile(mut specs: Vec<RuleSpec<'_>>) -> Result<Self, MatcherError> {
        if let Some(compiled) = plain::try_build(&mut specs)? {
            return Ok(compiled);
        }
        for spec in &mut specs {
            spec.transform = Transform::checked(spec.transform.bits())?;
        }
        specs.sort_unstable_by_key(|s| (s.transform, s.id));
        if specs.is_empty() {
            return Err(MatcherError::EmptyPatterns);
        }

        let mut rules = Vec::with_capacity(specs.len());
        let mut parsed = Vec::with_capacity(specs.len());
        let mut pipelines = BTreeMap::<Transform, Vec<usize>>::new();
        let mut has_vetoes = false;
        let mut cross_view_segment_id = 1usize;
        for spec in specs {
            let (transform, id) = (spec.transform, spec.id);
            let literal_pipeline = transform.literal_pipeline();
            let segments = syntax::parse(&spec.expression, literal_pipeline)
                .map_err(|reason| MatcherError::InvalidRule { id, reason })?;
            let index = rules.len();
            let positive = segments
                .iter()
                .take_while(|segment| !segment.negative)
                .count();
            let has_negative = positive < segments.len();
            has_vetoes |= has_negative;
            let (primary, companion) = input::rule_views(transform, &segments);
            let cross_view_segments = companion.is_some() && positive > 1;
            let cross_view_base =
                cross_view_segments.then(|| NonZeroUsize::new(cross_view_segment_id).unwrap());
            if cross_view_segments {
                cross_view_segment_id += positive;
            }
            rules.push(CompiledRule {
                transform: spec.transform,
                id: spec.id,
                expression: spec.expression.into(),
                positive,
                has_negative,
                cross_view_base,
            });
            pipelines.entry(primary).or_default().push(index);
            if let Some(other) = companion {
                pipelines.entry(other).or_default().push(index);
            }
            parsed.push(segments);
        }
        let mut groups = Vec::with_capacity(pipelines.len());
        for (pipeline, group_rules) in pipelines {
            groups.push(Group::build(pipeline, group_rules, &parsed, &rules)?);
        }
        let literal_exists = groups.iter().all(Group::literal_only);
        let input = InputPlan::build(&groups, &parsed, &rules);
        let has_shared_facts = groups.iter().any(|group| !group.fact_limits.is_empty());
        let shared_prefixes = crate::views::SharedPrefixes::new(groups.iter().map(|g| g.pipeline));
        let existence_plan = ExistencePlan::build(&groups, literal_exists, &shared_prefixes);
        let evaluation_plan =
            EvaluationPlan::build(&groups, &rules, &parsed, literal_exists, has_vetoes);
        Ok(Self {
            rules: RuleStore::General(rules),
            by_id: Box::default(),
            input,
            evaluation_plan,
            groups,
            existence_plan,
            has_shared_facts,
            shared_prefixes,
        })
    }

    #[inline]
    pub(crate) fn rule_count(&self) -> usize {
        match &self.rules {
            RuleStore::General(rules) => rules.len(),
            RuleStore::Plain(rules) => rules.len(),
        }
    }

    #[inline]
    pub(crate) fn general_rules(&self) -> &[CompiledRule] {
        match &self.rules {
            RuleStore::General(rules) => rules,
            RuleStore::Plain(_) => unreachable!("general query requires general rules"),
        }
    }

    #[inline]
    pub(crate) fn plain_rules(&self) -> Option<&plain::PackedRules> {
        match &self.rules {
            RuleStore::Plain(rules) => Some(rules),
            RuleStore::General(_) => None,
        }
    }

    #[cfg(feature = "diagnostics")]
    pub(crate) fn heap_bytes(&self) -> usize {
        size_of_val(&*self.by_id)
            + self.input.heap_bytes()
            + match &self.rules {
                RuleStore::Plain(rules) => rules.heap_bytes(),
                RuleStore::General(rules) => {
                    rules.capacity() * size_of::<CompiledRule>()
                        + rules
                            .iter()
                            .map(|rule| rule.expression.len())
                            .sum::<usize>()
                }
            }
            + self.evaluation_plan.heap_bytes()
            + self.groups.capacity() * size_of::<Group>()
            + self.groups.iter().map(Group::heap_bytes).sum::<usize>()
    }
}

#[cfg(test)]
mod tests;
