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
pub(crate) use plain::{PackedRules, PlainIndex, WindowGoal};
use plan::EvaluationPlan;
pub(crate) use plan::ExistencePlan;

use crate::{
    MatcherError, RuleId,
    search::Index,
    syntax::{self, Guard},
    views::Transform,
};

pub(crate) struct RuleSpec<'a> {
    pub transform: Transform,
    pub id: RuleId,
    pub kind: crate::RuleKind,
    pub text: Cow<'a, str>,
}

pub(crate) struct Compiled {
    rules: RuleStore,
    input: InputPlan,
    pub groups: Vec<Group>,
    pub(crate) existence_plan: ExistencePlan,
    evaluation_plan: EvaluationPlan,
    pub shared_prefixes: crate::views::SharedPrefixes,
}

enum RuleStore {
    General(Vec<CompiledRule>),
    Plain(plain::PackedRules),
}

pub(crate) struct CompiledRule {
    transform: Transform,
    id: RuleId,
    kind: crate::RuleKind,
    text: Box<str>,
    pub positive: usize,
    pub has_negative: bool,
    pub cross_view_base: Option<NonZeroUsize>,
}

impl CompiledRule {
    #[inline]
    pub(crate) fn id(&self) -> RuleId {
        self.id
    }
}

pub(crate) struct Group {
    pub pipeline: Transform,
    has_companion: bool,
    ascii_folded: bool,
    emoji_inert: bool,
    pub rules: Vec<RuleIndex>,
    pub segments: Vec<CompiledSegment>,
    pub index: Index,
    plan: GroupPlan,
    dispatch: Vec<Range<usize>>,
    subscribers: Vec<Subscriber>,
    fact_slots: Vec<Option<NonZeroUsize>>,
    pub fact_limits: Vec<usize>,
    guarded_rules: Option<Vec<Guard>>,
}

enum GroupPlan {
    Stream,
    Shift(Box<crate::views::Shift>),
    Literals(Option<crate::views::RomanizedTokens>),
    SingleLiteral(Option<crate::views::RomanizedToken>),
    Local {
        masks: Option<Box<RuleMasks>>,
        anchors: Option<Box<AnchorPlan>>,
    },
    Segments,
    DirectMajority,
}

// Only the group translates local rule slots into dictionary slots.
// Neither index is a caller's RuleId.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct RuleIndex(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LocalRuleIndex(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SegmentIndex(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CrossViewId(NonZeroUsize);

impl CrossViewId {
    pub(crate) fn index(self) -> usize {
        self.0.get() - 1
    }
}

impl Group {
    pub(crate) fn rule_index(&self, local: LocalRuleIndex) -> RuleIndex {
        self.rules[local.0]
    }

    pub(crate) fn segment(&self, index: SegmentIndex) -> &CompiledSegment {
        &self.segments[index.0]
    }
}

pub(crate) struct CompiledSegment {
    pub local_rule: LocalRuleIndex,
    pub canonical_id: Option<CrossViewId>,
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

#[derive(Default)]
struct SkippedRules {
    total: usize,
    examples: Vec<(RuleId, String)>,
    first_error: Option<MatcherError>,
}

impl SkippedRules {
    fn record(&mut self, id: RuleId, reason: impl std::fmt::Display) {
        self.total += 1;
        if self.examples.len() < 10 {
            self.examples.push((id, reason.to_string()));
        }
    }

    fn reject(&mut self, id: RuleId, error: MatcherError) {
        match &error {
            MatcherError::InvalidRule { reason, .. } => self.record(id, reason),
            _ => self.record(id, &error),
        }
        self.first_error.get_or_insert(error);
    }

    fn report(&self) {
        use std::io::Write;
        if self.total == 0 {
            return;
        }
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(
            stderr,
            "WARN matcher: skipped {} rules (showing {})",
            self.total,
            self.examples.len()
        );
        for (id, reason) in &self.examples {
            let _ = writeln!(stderr, "  rule {id}: {reason}");
        }
    }
}

impl Compiled {
    pub(crate) fn rule(&self, id: RuleId) -> Option<crate::Rule<'_>> {
        let index = match &self.rules {
            RuleStore::Plain(p) => p.index_of(id)?,
            RuleStore::General(rules) => rules.binary_search_by_key(&id, CompiledRule::id).ok()?,
        };
        Some(self.rule_at(index))
    }

    #[cfg(any(feature = "serde", test))]
    pub(crate) fn rules(&self) -> impl ExactSizeIterator<Item = crate::Rule<'_>> + Clone {
        (0..self.rule_count()).map(|i| {
            let index = match &self.rules {
                RuleStore::Plain(p) => p.ordered_index(i),
                RuleStore::General(_) => i,
            };
            self.rule_at(index)
        })
    }

    fn rule_at(&self, index: usize) -> crate::Rule<'_> {
        match &self.rules {
            RuleStore::Plain(p) => p.rule(index),
            RuleStore::General(rules) => {
                let rule = &rules[index];
                crate::Rule {
                    id: rule.id,
                    transform: rule.transform,
                    kind: rule.kind,
                    text: &rule.text,
                }
            }
        }
    }

    pub(crate) fn build(mut specs: Vec<RuleSpec<'_>>) -> Result<Self, MatcherError> {
        // Preserve input order for equal IDs. Only a valid rule claims its ID.
        specs.sort_by_key(|s| s.id);
        if !specs.windows(2).any(|pair| pair[0].id == pair[1].id)
            && let Some(compiled) = plain::try_build(&mut specs)?
        {
            return Ok(compiled);
        }
        Self::build_general(specs)
    }

    fn build_general(specs: Vec<RuleSpec<'_>>) -> Result<Self, MatcherError> {
        let mut rules = Vec::with_capacity(specs.len());
        let mut parsed = Vec::with_capacity(specs.len());
        let mut pipelines = BTreeMap::<Transform, (Vec<usize>, bool)>::new();
        let mut has_vetoes = false;
        let mut cross_view_segment_id = 1usize;
        let mut skipped = SkippedRules::default();
        // Bound the number of replacement-pool scans across the dictionary.
        let mut romanize_budget = 64;
        // Keep the backing strings in place until all borrowed terms have
        // been interned. Invalid rules can leave holes in the input order.
        let mut accepted = Vec::with_capacity(specs.len());
        for (slot, spec) in specs.iter().enumerate() {
            let id = spec.id;
            if rules.last().is_some_and(|r: &CompiledRule| r.id == id) {
                skipped.record(id, "duplicate rule ID");
                continue;
            }
            let transform = match Transform::checked(spec.transform.bits()) {
                Ok(t) => t,
                Err(error) => {
                    skipped.reject(id, error);
                    continue;
                }
            };
            let segments = match syntax::parse(spec.kind, &spec.text, transform.literal_pipeline())
            {
                Ok(segments) => segments,
                Err(reason) => {
                    skipped.reject(id, MatcherError::InvalidRule { id, reason });
                    continue;
                }
            };
            let index = rules.len();
            let positive = segments
                .iter()
                .take_while(|segment| !segment.negative)
                .count();
            let has_negative = positive < segments.len();
            has_vetoes |= has_negative;
            let pipeline = input::simplify(transform, &segments, &mut romanize_budget);
            let (primary, companion) = input::rule_views(pipeline, &segments);
            let cross_view_segments = companion.is_some() && positive > 1;
            let cross_view_base =
                cross_view_segments.then(|| NonZeroUsize::new(cross_view_segment_id).unwrap());
            if cross_view_segments {
                cross_view_segment_id += positive;
            }
            accepted.push(slot);
            rules.push(CompiledRule {
                transform,
                id: spec.id,
                kind: spec.kind,
                text: Box::default(),
                positive,
                has_negative,
                cross_view_base,
            });
            let (members, shared) = pipelines.entry(primary).or_default();
            members.push(index);
            if let Some(other) = companion {
                *shared = true;
                let (members, shared) = pipelines.entry(other).or_default();
                members.push(index);
                *shared = true;
            }
            parsed.push(segments);
        }
        skipped.report();
        if rules.is_empty() {
            return Err(skipped.first_error.unwrap_or(MatcherError::EmptyPatterns));
        }
        let mut groups = Vec::with_capacity(pipelines.len());
        for (pipeline, (group_rules, shared)) in pipelines {
            groups.push(Group::build(
                pipeline,
                group_rules,
                &parsed,
                &rules,
                shared,
            )?);
        }
        let literal_exists = groups.iter().all(Group::literal_only);
        let shared_prefixes = crate::views::SharedPrefixes::new(groups.iter().map(|g| g.pipeline));
        let existence_plan = ExistencePlan::build(&groups, literal_exists, &shared_prefixes);
        let evaluation_plan =
            EvaluationPlan::build(&mut groups, &rules, &parsed, literal_exists, has_vetoes);
        // Global anchor queries visit their original groups directly.
        let input = match evaluation_plan {
            EvaluationPlan::Anchored(_) => InputPlan::Separate,
            _ => InputPlan::build(&groups, &parsed, &rules),
        };
        let mut specs = specs;
        for (rule, slot) in rules.iter_mut().zip(accepted) {
            rule.text = std::mem::take(&mut specs[slot].text).into();
        }
        Ok(Self {
            rules: RuleStore::General(rules),
            input,
            evaluation_plan,
            groups,
            existence_plan,
            shared_prefixes,
        })
    }

    #[inline]
    pub(crate) fn rule_count(&self) -> usize {
        match &self.rules {
            RuleStore::General(rules) => rules.len(),
            RuleStore::Plain(rules) => rules.rule_count(),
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
}

#[cfg(test)]
#[path = "../../tests/unit/compiler.rs"]
mod tests;
