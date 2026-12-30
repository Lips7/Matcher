mod anchors;
mod dispatch;
mod facts;
mod frontier;
mod group;
mod input;
mod masked;
mod plain;
mod plan;

use std::{borrow::Cow, collections::BTreeMap, num::NonZeroUsize, ops::Deref, sync::Arc};

pub(crate) use anchors::AnchorPlan;
pub(crate) use facts::{PositionCheck, SUFFICIENT, spelling_bit};
pub(crate) use frontier::{Check, Owner, Start, Starts};
pub(crate) use input::FoldedLiterals;
use input::InputPlan;
pub(crate) use masked::RuleMasks;
pub(crate) use plain::{PackedRules, PlainIndex, WindowGoal};
use plan::EvaluationPlan;
pub(crate) use plan::ExistencePlan;

use crate::{
    MatcherError, RuleId,
    search::Index,
    syntax::{self, Guard, Items},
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
    pub(crate) starts: Option<Box<Starts>>,
    pub(crate) facts: facts::Facts,
    pub groups: Vec<Group>,
    pub(crate) existence_plan: ExistencePlan,
    evaluation_plan: EvaluationPlan,
    pub shared_prefixes: crate::views::SharedPrefixes,
}

enum RuleStore {
    General {
        rules: Vec<CompiledRule>,
        text: String,
    },
    Plain(plain::PackedRules),
}

pub(crate) struct CompiledRule {
    transform: Transform,
    id: RuleId,
    kind: crate::RuleKind,
    text_end: usize,
    pub positive: usize,
    pub has_negative: bool,
    term_start: usize,
}

impl CompiledRule {
    pub(crate) fn allows_deletions(&self) -> bool {
        self.transform.contains(Transform::DELETE)
    }

    #[inline]
    pub(crate) fn id(&self) -> RuleId {
        self.id
    }
}

struct RuleInput<'a> {
    rules: &'a [CompiledRule],
    parsed: &'a [syntax::Parsed<'a>],
    plan: &'a EvaluationPlan,
}

impl RuleInput<'_> {
    // Every positive segment needs at least one possible alternative.
    fn requires_non_ascii(&self, id: usize) -> bool {
        self.parsed[id][..self.rules[id].positive]
            .iter()
            .any(|s| s.alternatives.iter().all(|t| !t.literal.is_ascii()))
    }
}

// A pipeline owns its local decisions. Companion and reduced views can
// borrow the same scanner and posting lists without duplicating the table.
#[derive(Clone)]
pub(crate) struct Group {
    pub pipeline: Transform,
    has_companion: bool,
    pub(crate) ascii_folded: bool,
    emoji_inert: bool,
    pub(crate) stable_terms: bool,
    pub(crate) source_witness: bool,
    pub(crate) requires_non_ascii: bool,
    pub(crate) prefer_byte_scan: bool,
    pub(crate) normalization_check: Option<u16>,
    pub(crate) separators_inert: bool,
    plan: GroupPlan,
    dictionary: Arc<Dictionary>,
}

impl Deref for Group {
    type Target = Dictionary;
    fn deref(&self) -> &Dictionary {
        &self.dictionary
    }
}

pub(crate) struct Dictionary {
    pub rules: Vec<RuleIndex>,
    pub index: Index,
    pub(crate) quads: Option<Box<crate::search::Quads>>,
    pub targets: Vec<Items<Evidence>>,
    pub raw_words: Box<[Option<Box<str>>]>,
    pub starts: Option<Box<crate::search::Impact>>,
    pub normalized: Option<Box<crate::search::Normalized>>,
    pub distinct_conditions: usize,
    pub unguarded: bool,
    pub uncounted: bool,
    // A complete rule can settle early only when no veto can invalidate it.
    pub early_witness: bool,
    literal_count: usize,
    posting_count: usize,
    posting_offsets: Box<[usize]>,
    literal_masks: Box<[u64]>,
    subscribers: Vec<LiteralSubscriber>,
    pub route_slots: Vec<Option<NonZeroUsize>>,
    pub limits: Vec<u32>,
    guarded_rules: Option<Vec<Guard>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    Raw,
    Compact,
    Transformed,
}

const SHARED_FACT_FANOUT: usize = 8;

pub(crate) struct Evidence {
    pub fact: usize,
    pub threshold: u32,
    pub negative: bool,
    pub guard: Guard,
    direct_owner: bool,
    pub scope: Scope,
}

#[derive(Clone)]
enum GroupPlan {
    AsciiSubset,
    SourcePrefix(Arc<crate::search::InStartOrder>),
    Stream,
    Shift(Box<crate::views::Shift>),
    Literals(Option<crate::views::RomanizedTokens>),
    SingleLiteral(Option<crate::views::RomanizedToken>),
    // Complete IDs only. Local plans cannot verify raw spellings.
    Tagged(Arc<masked::TaggedMasks>),
    Expressions {
        direct_majority: bool,
        masks: Option<Arc<RuleMasks>>,
        anchors: Option<Arc<AnchorPlan>>,
    },
}

// Only the group translates local rule slots into dictionary slots.
// Neither index is a caller's RuleId.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct RuleIndex(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LocalRuleIndex(pub usize);

impl Group {
    pub(crate) fn rule_index(&self, local: LocalRuleIndex) -> RuleIndex {
        self.rules[local.0]
    }
}

struct CompiledSegment {
    local_rule: LocalRuleIndex,
    edge: usize,
    unique: bool,
    duplicate: bool,
    threshold: u32,
    negative: bool,
}

#[derive(Clone, Copy)]
struct Subscriber {
    // Local rule in literal plans, segment index in segment plans.
    target: usize,
    guard: Guard,
    // An unconditional hit proves the entire rule, including OR alternatives.
    direct: bool,
}

impl Subscriber {
    fn new(target: usize, guard: Guard, direct: bool) -> Self {
        Self {
            target,
            guard,
            direct,
        }
    }
    fn target(self) -> usize {
        self.target
    }
    fn guard(self) -> Guard {
        self.guard
    }
    fn direct(self) -> bool {
        self.direct
    }
}

// Every rule has a distinct u32 public ID, so its zero-based ordinal
// also fits in u32. Keep both together for direct result delivery.
#[derive(Clone, Copy)]
pub(crate) struct LiteralSubscriber {
    ordinal: u32,
    pub id: RuleId,
}

impl LiteralSubscriber {
    #[inline]
    pub(crate) fn rule(self) -> RuleIndex {
        RuleIndex(self.ordinal as usize)
    }
}

pub(crate) struct LiteralHit<'a> {
    subscribers: &'a [LiteralSubscriber],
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
            RuleStore::General { rules, .. } => {
                rules.binary_search_by_key(&id, CompiledRule::id).ok()?
            }
        };
        Some(self.rule_at(index))
    }

    #[cfg(any(feature = "serde", test))]
    pub(crate) fn rules(&self) -> impl ExactSizeIterator<Item = crate::Rule<'_>> + Clone {
        (0..self.rule_count()).map(|i| {
            let index = match &self.rules {
                RuleStore::Plain(p) => p.ordered_index(i),
                RuleStore::General { .. } => i,
            };
            self.rule_at(index)
        })
    }

    // A literal proof identifies the only possible answer. Keep general
    // expressions on their own count and boundary evaluation paths.
    pub(crate) fn sole_literal_id(&self) -> Option<RuleId> {
        (self.rule_count() == 1 && self.literal_queries()).then(|| self.rule_at(0).id)
    }

    fn rule_at(&self, index: usize) -> crate::Rule<'_> {
        match &self.rules {
            RuleStore::Plain(p) => p.rule(index),
            RuleStore::General { rules, text } => {
                let rule = &rules[index];
                let start = if index == 0 {
                    0
                } else {
                    rules[index - 1].text_end
                };
                crate::Rule {
                    id: rule.id,
                    transform: rule.transform,
                    kind: rule.kind,
                    text: &text[start..rule.text_end],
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
        let mut parser = syntax::Parser::default();
        let mut terms = Vec::with_capacity(specs.len());
        let mut pipelines = BTreeMap::<Transform, (Vec<usize>, bool)>::new();
        let mut has_vetoes = false;
        let mut scopes = Vec::with_capacity(specs.len());
        let mut literal_exists = true;
        let mut skipped = SkippedRules::default();
        // Bound the number of replacement-pool scans across the dictionary.
        let mut romanize_budget = 64;
        // Keep the backing strings in place until all borrowed terms have
        // been interned. Invalid rules can leave holes in the input order.
        let mut accepted = Vec::with_capacity(specs.len());
        let mut bytes = 0;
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
            let term_start = terms.len();
            if let Err(reason) = parser.parse(
                spec.kind,
                &spec.text,
                transform.literal_pipeline(),
                &mut terms,
            ) {
                skipped.reject(id, MatcherError::InvalidRule { id, reason });
                continue;
            }
            let segments = &terms[term_start..];
            let index = rules.len();
            let positive = segments
                .iter()
                .take_while(|segment| !segment.negative)
                .count();
            let has_negative = positive < segments.len();
            has_vetoes |= has_negative;
            let pipeline = input::simplify(transform, segments, &mut romanize_budget);
            let (primary, companion) = input::rule_views(pipeline, segments);
            scopes.push((primary, companion));
            literal_exists &= syntax::is_direct(segments);
            accepted.push(slot);
            bytes += spec.text.len();
            rules.push(CompiledRule {
                transform,
                id: spec.id,
                kind: spec.kind,
                text_end: bytes,
                positive,
                has_negative,
                term_start,
            });
            let (members, shared) = pipelines.entry(primary).or_default();
            members.push(index);
            if let Some(other) = companion {
                *shared = true;
                let (members, shared) = pipelines.entry(other).or_default();
                members.push(index);
                *shared = true;
            }
        }
        drop(parser);
        skipped.report();
        if rules.is_empty() {
            return Err(skipped.first_error.unwrap_or(MatcherError::EmptyPatterns));
        }
        let terms = terms.into_boxed_slice();
        let parsed: Vec<_> = rules
            .iter()
            .enumerate()
            .map(|(i, rule)| {
                let end = rules.get(i + 1).map_or(terms.len(), |r| r.term_start);
                &terms[rule.term_start..end]
            })
            .collect();
        let mut evaluation_plan =
            EvaluationPlan::build(pipelines.len(), &rules, &parsed, literal_exists, has_vetoes);
        let mut layout = facts::Layout::new(scopes, if literal_exists { 0 } else { terms.len() });
        let mut groups = Vec::with_capacity(pipelines.len());
        // Keep separate groups available until the combined index fits.
        // They can stop delivering repeated terms to long subscriber lists.
        if let EvaluationPlan::JointFold(pipeline) = evaluation_plan {
            let source = RuleInput {
                rules: &rules,
                parsed: &parsed,
                plan: &evaluation_plan,
            };
            let ids = (0..rules.len()).collect();
            if let Ok((group, _)) =
                Group::build(pipeline, ids, &source, false, None, &mut layout, None)
                && plan::prefer_joint(&source, layout.max_fanout(), &group)
            {
                groups.push(group);
                pipelines.clear();
            } else {
                evaluation_plan = EvaluationPlan::General;
                layout.restart();
            }
        }
        let source = RuleInput {
            rules: &rules,
            parsed: &parsed,
            plan: &evaluation_plan,
        };
        while let Some((pipeline, (ids, shared))) = pipelines.pop_first() {
            // DELETE is the first stage. Only pair exact companion sets.
            let other = pipeline | Transform::DELETE;
            let companion = (shared
                && other != pipeline
                && pipelines
                    .get(&other)
                    .is_some_and(|(members, shared)| *shared && *members == ids))
            .then_some(other);
            let (group, paired) =
                Group::build(pipeline, ids, &source, shared, companion, &mut layout, None)?;
            groups.push(group);
            if let Some(paired) = paired {
                pipelines.remove(&other);
                groups.push(paired);
            }
        }
        groups.sort_unstable_by_key(|g| g.pipeline);
        let shared_prefixes = crate::views::SharedPrefixes::new(groups.iter().map(|g| g.pipeline));
        let existence_plan = ExistencePlan::build(&groups, literal_exists, &shared_prefixes);
        let mut input = if groups.iter().all(|g| g.local_anchors().is_some()) {
            InputPlan::Separate
        } else {
            InputPlan::build(&groups, &source, &mut layout)
        };
        let starts = Starts::compile(&source, &layout, &groups, &input);
        let mut facts = layout.finish(&rules);
        if matches!(input, InputPlan::Combined(_))
            || matches!(evaluation_plan, EvaluationPlan::JointFold(_))
        {
            let group = match &input {
                InputPlan::Combined(group) => group.as_ref(),
                _ => &groups[0],
            };
            // A joined scan may need raw and transformed neighbors for
            // the same occurrence. Keep its guarded facts on sparse lists.
            facts.masks = facts
                .rule_blocks(&rules, group.unguarded.then_some(group))
                .map(Box::new);
            facts.prepare_pending(&rules, group);
        } else if let [group] = groups.as_slice()
            && matches!(input, InputPlan::Separate)
            && matches!(evaluation_plan, EvaluationPlan::General)
            && (group.pipeline.is_empty() || group.pipeline == Transform::NORMALIZE)
            && !group.uncounted
            && group.local_anchors().is_none()
            && group.local_masks().is_none()
            && !group.targets.is_empty()
            && group.targets.len() <= input::MAX_TABLE_POSTINGS
            && rules.len() <= 128
            && let Some(table) = facts
                .rule_blocks(&rules, Some(group))
                .and_then(|blocks| blocks.dense)
        {
            // The table owns its rows. Release temporary sparse postings
            // and leave the joined source-verification plan disabled.
            input = InputPlan::Counted(table);
        }
        let evaluation_plan = if literal_exists
            && groups.iter().all(Group::single_literal_proof)
            && groups.iter().map(|g| g.rules.len()).sum::<usize>() == rules.len()
        {
            EvaluationPlan::IndependentLiterals
        } else if literal_exists
            && let [group] = groups.as_slice()
            && !group.has_companion
            && group.literal_only()
            && rules.len() > 1
            && match group.pipeline {
                Transform::NONE => !group.single_posting_literals(),
                Transform::NORMALIZE => {
                    group.normalized.is_some()
                        || group.ascii_folded
                        || matches!(input, InputPlan::AsciiLiterals(_))
                }
                _ => false,
            }
        {
            if group.single_posting_literals() {
                EvaluationPlan::AlignedLiterals
            } else {
                EvaluationPlan::AlignedAlternatives {
                    first_positions: plan::first_positions(group, &parsed),
                }
            }
        } else {
            evaluation_plan
        };
        drop(terms);
        let mut text = String::with_capacity(bytes);
        for slot in accepted {
            text.push_str(&specs[slot].text);
        }
        Ok(Self {
            rules: RuleStore::General { rules, text },
            input,
            starts,
            facts,
            evaluation_plan,
            groups,
            existence_plan,
            shared_prefixes,
        })
    }

    #[inline]
    pub(crate) fn rule_count(&self) -> usize {
        match &self.rules {
            RuleStore::General { rules, .. } => rules.len(),
            RuleStore::Plain(rules) => rules.rule_count(),
        }
    }

    #[inline]
    pub(crate) fn general_rules(&self) -> &[CompiledRule] {
        match &self.rules {
            RuleStore::General { rules, .. } => rules,
            RuleStore::Plain(_) => unreachable!("general query requires general rules"),
        }
    }

    #[inline]
    pub(crate) fn plain_rules(&self) -> Option<&plain::PackedRules> {
        match &self.rules {
            RuleStore::Plain(rules) => Some(rules),
            RuleStore::General { .. } => None,
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/compiler.rs"]
mod tests;
