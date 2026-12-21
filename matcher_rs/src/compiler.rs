//! Compile parsed rules into immutable groups and query plans.

mod anchors;
mod dispatch;
mod group;
mod input;
mod masked;
mod plain;
mod plan;

use std::{borrow::Cow, collections::BTreeMap, num::NonZeroUsize, ops::Range};

pub(crate) use anchors::AnchorPlan;
use input::InputPlan;
pub(crate) use masked::RuleMasks;
pub(crate) use plain::PackedRules;
use plan::{EvaluationPlan, ExistencePlan};

use crate::{
    MatcherError, SimpleResult,
    search::Index,
    syntax::{self, Guard, UNCONDITIONAL},
    views::ProcessType,
};

pub(crate) struct RuleSpec<'a> {
    pub process_type: ProcessType,
    pub id: u32,
    pub expression: Cow<'a, str>,
}

pub(crate) struct Compiled {
    rules: RuleStore,
    input: InputPlan,
    pub groups: Vec<Group>,
    existence_plan: ExistencePlan,
    pub has_shared_facts: bool,
    evaluation_plan: EvaluationPlan,
    pub shared_prefixes: crate::views::SharedPrefixes,
}

enum RuleStore {
    General(Vec<Rule>),
    Plain(plain::PackedRules),
}

pub(crate) struct Rule {
    process_type: ProcessType,
    id: u32,
    expression: String,
    pub positive: usize,
    pub has_negative: bool,
    pub cross_view_base: Option<NonZeroUsize>,
}

impl Rule {
    pub(crate) fn matching(&self) -> SimpleResult<'_> {
        SimpleResult {
            word_id: self.id,
            word: Cow::Borrowed(&self.expression),
        }
    }
    pub(crate) fn position_key(&self) -> (u8, u32) {
        (self.process_type.bits(), self.id)
    }
}

pub(crate) struct Group {
    pub pipeline: ProcessType,
    ascii_folded: bool,
    pub rules: Vec<usize>,
    pub segments: Vec<CompiledSegment>,
    pub index: Index,
    literal_proof: bool,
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
    // Local rule in literal plans; segment index in general plans.
    target: usize,
    guard: Guard,
}

pub(crate) const ALL_GUARDS_ACCEPT_CLASS: Guard = 1 << 3;

/// All rules in the postings are proven by this one literal occurrence.
pub(crate) struct LiteralHit<'a> {
    group: &'a Group,
    subscribers: &'a [Subscriber],
    pub fact: Option<usize>,
}

/// Return the views required by a rule, retaining the raw fast path for
/// alternative-only existence queries. Deletion preserves every occurrence
/// of a stable literal, including multiplicity and original endpoints.
/// Word boundaries can change even when the literal itself survives.
fn rule_views(
    process: ProcessType,
    segments: &[syntax::Segment],
) -> (ProcessType, Option<ProcessType>) {
    let literal = process.literal_pipeline();
    if literal == process {
        return (process, None);
    }
    if process == ProcessType::DELETE
        && !matches!(segments, [s] if s.threshold == 1 && s.alternatives.len() > 1)
    {
        let mut terms = segments.iter().flat_map(|s| &s.alternatives);
        if terms
            .all(|t| t.guard == UNCONDITIONAL && process.apply(&t.literal) == t.literal.as_str())
        {
            return (process, None);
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
    (process, Some(literal))
}

impl Compiled {
    pub(crate) fn build(mut specs: Vec<RuleSpec<'_>>) -> Result<Self, MatcherError> {
        if let Some(compiled) = plain::try_build(&mut specs)? {
            return Ok(compiled);
        }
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
        let mut has_vetoes = false;
        let mut cross_view_segment_id = 1usize;
        for ((process_type, id), spec) in unique {
            let literal_pipeline = process_type.literal_pipeline();
            let segments = syntax::parse(&spec.expression, literal_pipeline)
                .map_err(|reason| MatcherError::InvalidRule { id, reason })?;
            let index = rules.len();
            let positive = segments
                .iter()
                .take_while(|segment| !segment.negative)
                .count();
            let has_negative = positive < segments.len();
            has_vetoes |= has_negative;
            let (primary, companion) = rule_views(process_type, &segments);
            let cross_view_segments = companion.is_some() && positive > 1;
            let cross_view_base =
                cross_view_segments.then(|| NonZeroUsize::new(cross_view_segment_id).unwrap());
            if cross_view_segments {
                cross_view_segment_id += positive;
            }
            rules.push(Rule {
                process_type: spec.process_type,
                id: spec.id,
                expression: spec.expression.into_owned(),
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
            input,
            evaluation_plan,
            groups,
            existence_plan,
            has_shared_facts,
            shared_prefixes,
        })
    }

    #[inline]
    pub(crate) fn input_groups(&self, text: &str) -> &[Group] {
        match &self.input {
            InputPlan::Filter(filter) if !filter.possible(text) => &[],
            InputPlan::Identity(pair)
                if text.len() <= 64 && !crate::views::may_change(text, pair.0) =>
            {
                std::slice::from_ref(&pair.1)
            }
            _ => &self.groups,
        }
    }

    fn identity_group(&self) -> Option<&Group> {
        match &self.input {
            InputPlan::Identity(pair) => Some(&pair.1),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn literal_queries(&self) -> bool {
        self.evaluation_plan == EvaluationPlan::Literals
    }

    #[inline]
    pub(crate) fn direct_proofs(&self) -> bool {
        self.evaluation_plan == EvaluationPlan::Direct
    }

    #[inline]
    pub(crate) fn final_candidates(&self) -> bool {
        matches!(
            self.evaluation_plan,
            EvaluationPlan::Direct | EvaluationPlan::Masked(_)
        )
    }

    #[inline]
    pub(crate) fn rule_masks(&self) -> Option<&RuleMasks> {
        match &self.evaluation_plan {
            EvaluationPlan::Masked(plan) => Some(plan),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn anchor_plan(&self) -> Option<&AnchorPlan> {
        match &self.evaluation_plan {
            EvaluationPlan::Anchored(plan) => Some(plan),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn raw_veto(&self) -> Option<&str> {
        match &self.evaluation_plan {
            EvaluationPlan::SingleVeto(needle) => Some(needle),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn rule_count(&self) -> usize {
        match &self.rules {
            RuleStore::General(rules) => rules.len(),
            RuleStore::Plain(rules) => rules.len(),
        }
    }

    #[inline]
    pub(crate) fn general_rules(&self) -> &[Rule] {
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

    pub(crate) fn heap_bytes(&self) -> usize {
        self.input.heap_bytes()
            + match &self.rules {
                RuleStore::Plain(rules) => rules.heap_bytes(),
                RuleStore::General(rules) => {
                    rules.capacity() * size_of::<Rule>()
                        + rules
                            .iter()
                            .map(|rule| rule.expression.capacity())
                            .sum::<usize>()
                }
            }
            + self.raw_veto().map_or(0, str::len)
            + self.anchor_plan().map_or(0, AnchorPlan::heap_bytes)
            + self.rule_masks().map_or(0, RuleMasks::heap_bytes)
            + self.groups.capacity() * size_of::<Group>()
            + self
                .groups
                .iter()
                .chain(self.identity_group())
                .map(|group| {
                    group.index.heap_bytes()
                        + group.rules.capacity() * size_of::<usize>()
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
    pub(crate) fn shared_literal_views(&self) -> bool {
        matches!(self.existence_plan, ExistencePlan::SharedViews)
    }

    #[inline]
    pub(crate) fn literal_exists(&self, text: &str) -> Option<bool> {
        match self.existence_plan {
            ExistencePlan::General => None,
            ExistencePlan::OriginalLiteral => Some(self.groups[0].index.is_match(text)),
            ExistencePlan::SharedViews => Some(self.any_literal_group::<true>(text).is_some()),
            ExistencePlan::Views => Some(
                self.query_groups(text)
                    .any(|group| group.literal_exists(text)),
            ),
        }
    }
}

#[cfg(test)]
mod tests;
