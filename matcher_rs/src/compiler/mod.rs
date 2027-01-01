mod anchors;
mod build;
mod dispatch;
mod facts;
mod frontier;
mod group;
mod input;
mod masked;
mod plain;
mod plan;

use std::{borrow::Cow, num::NonZeroUsize, ops::Deref, sync::Arc};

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
    pub(crate) folded_starts: Option<Box<crate::search::FoldedStarts>>,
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
