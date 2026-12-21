mod anchors;
mod dispatch;
mod group;
mod masked;
mod plain;

use std::{borrow::Cow, collections::BTreeMap, num::NonZeroUsize, ops::Range};

pub(crate) use anchors::AnchorPlan;
pub(crate) use masked::RuleMasks;
pub(crate) use plain::PackedRules;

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

#[derive(Clone, Copy)]
enum ExistencePlan {
    General,
    OriginalLiteral,
    Views,
    SharedViews,
}

#[derive(Debug, PartialEq, Eq)]
enum EvaluationPlan {
    Literals,
    Direct,
    SingleVeto(Box<str>),
    Anchored(Box<AnchorPlan>),
    Masked(Box<RuleMasks>),
    General,
}

pub(crate) struct Compiled {
    rules: RuleStore,
    identity: Option<Box<(u8, Group)>>,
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
        // A single source scan suffices when all views are unchanged.
        // Rules are sorted by pipeline. A lone Delete pipeline already
        // has a cheaper test for skipping its redundant companion.
        // Bound duplicated postings before constructing the extra index.
        const MAX_IDENTITY_POSTINGS: usize = 512 * 1024;
        let identity = if groups.len() > 1
            && rules[0].process_type != rules[rules.len() - 1].process_type
            && groups.iter().map(|g| g.subscribers.len()).sum::<usize>() <= MAX_IDENTITY_POSTINGS
        {
            let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());
            Group::build(
                ProcessType::NONE,
                (0..rules.len()).collect(),
                &parsed,
                &rules,
            )
            .ok()
            .map(|group| Box::new((bits, group)))
        } else {
            None
        };
        let has_shared_facts = groups.iter().any(|group| !group.fact_limits.is_empty());
        let shared_prefixes = crate::views::SharedPrefixes::new(groups.iter().map(|g| g.pipeline));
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
        } else if groups.len() > 1
            && !shared_prefixes.is_empty()
            && let Some(first) = groups[0].pipeline.first_stage()
            && groups
                .iter()
                .all(|group| group.pipeline.first_stage() == Some(first))
        {
            ExistencePlan::SharedViews
        } else {
            ExistencePlan::Views
        };
        let evaluation_plan = if literal_exists {
            EvaluationPlan::Literals
        } else if groups.len() == 1 && !has_vetoes {
            EvaluationPlan::Direct
        } else if let [rule] = rules.as_slice()
            && rule.process_type == ProcessType::NONE
            && let [veto] = &parsed[0][rule.positive..]
            && veto.threshold == 1
            && let [term] = veto.alternatives.as_slice()
            && term.guard == UNCONDITIONAL
        {
            EvaluationPlan::SingleVeto(term.literal.as_str().into())
        } else if let [group] = groups.as_slice()
            && let Some(plan) = group.anchor_plan()
        {
            EvaluationPlan::Anchored(Box::new(plan))
        } else if let [group] = groups.as_slice()
            && let Some(plan) = group.rule_masks()
        {
            EvaluationPlan::Masked(Box::new(plan))
        } else {
            EvaluationPlan::General
        };
        Ok(Self {
            rules: RuleStore::General(rules),
            identity,
            evaluation_plan,
            groups,
            existence_plan,
            has_shared_facts,
            shared_prefixes,
        })
    }

    #[inline]
    pub(crate) fn input_groups(&self, text: &str) -> &[Group] {
        if text.len() <= 64
            && let Some((bits, group)) = self.identity.as_deref()
            && !crate::views::may_change(text, *bits)
        {
            return std::slice::from_ref(group);
        }
        &self.groups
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
        self.identity.as_deref().map_or(0, size_of_val)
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
                .chain(self.identity.as_deref().map(|(_, group)| group))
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
mod tests {
    use super::{Compiled, EvaluationPlan, ExistencePlan, RuleSpec};
    use crate::views::ProcessType;

    #[test]
    fn evaluation_plan_selection() {
        let plan = |rules: &[(ProcessType, &str)]| {
            Compiled::build(
                rules
                    .iter()
                    .enumerate()
                    .map(|(id, &(process_type, expression))| RuleSpec {
                        process_type,
                        id: id as u32,
                        expression: expression.into(),
                    })
                    .collect(),
            )
            .unwrap()
            .evaluation_plan
        };
        let raw = ProcessType::NONE;
        assert_eq!(
            plan(&[(raw, "alpha"), (raw, "beta")]),
            EvaluationPlan::Literals
        );
        assert_eq!(plan(&[(raw, r"\balpha\b")]), EvaluationPlan::Direct);
        assert_eq!(plan(&[(raw, "alpha&beta")]), EvaluationPlan::Direct);
        assert_eq!(
            plan(&[(raw, "alpha~beta")]),
            EvaluationPlan::SingleVeto("beta".into())
        );
        for rule in [
            "alpha~beta~beta",
            "alpha~beta|gamma",
            r"alpha~\bbeta",
            "alpha~beta~gamma",
        ] {
            assert_eq!(plan(&[(raw, rule)]), EvaluationPlan::General);
        }
        assert_eq!(
            plan(&[(raw, "alpha&beta"), (ProcessType::NORMALIZE, "gamma&delta")]),
            EvaluationPlan::General
        );
    }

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
    fn shared_literal_plan_requires_one_common_first_stage() {
        use ProcessType as P;
        let build = |pipelines: &[P]| {
            Compiled::build(
                pipelines
                    .iter()
                    .enumerate()
                    .flat_map(|(index, &process_type)| {
                        ["alpha", "臺灣", "beta"].into_iter().enumerate().map(
                            move |(word, expression)| RuleSpec {
                                process_type,
                                id: (index * 3 + word) as u32,
                                expression: expression.into(),
                            },
                        )
                    })
                    .collect(),
            )
            .unwrap()
        };
        let shared = build(&[
            P::VARIANT_NORM | P::NORMALIZE,
            P::VARIANT_NORM | P::ROMANIZE,
        ]);
        assert!(shared.shared_literal_views());
        for text in [
            "",
            "nothing",
            "ALPHA",
            "臺灣",
            "台湾",
            "beta",
            "🙂ＡＬＰＨＡ臺灣",
            "a-b",
            "ﬃ",
        ] {
            for text in [text.to_owned(), format!("{}{text}", "x".repeat(4096))] {
                let expected = shared.any_literal_group::<false>(&text);
                assert_eq!(
                    shared.any_literal_group::<true>(&text),
                    expected,
                    "{text:?}"
                );
                assert_eq!(shared.literal_exists(&text), Some(expected.is_some()));
                assert_eq!(
                    shared.any_literal(&text).map(|hit| hit.word_id),
                    expected.map(|id| shared.general_rules()[id].matching().word_id)
                );
            }
        }
        assert!(!build(&[P::NORMALIZE, P::ROMANIZE]).shared_literal_views());
        assert!(!build(&[P::NONE, P::NORMALIZE]).shared_literal_views());
        assert!(!build(&[P::NORMALIZE]).shared_literal_views());
    }

    #[test]
    fn literal_prefix_miss_keeps_crossing_matches() {
        let compiled = Compiled::build(
            ["alpha", "beta"]
                .into_iter()
                .enumerate()
                .map(|(id, word)| RuleSpec {
                    process_type: ProcessType::NORMALIZE,
                    id: id as u32,
                    expression: word.into(),
                })
                .collect(),
        )
        .unwrap();
        for (offset, early) in [(0, true), (62, false), (128, false)] {
            let text = format!("{}ALPHA{}", "x".repeat(offset), "x".repeat(4096));
            assert_eq!(
                compiled.groups[0].early_literal_rule(&text).is_some(),
                early
            );
            assert_eq!(compiled.literal_exists(&text), Some(true));
            assert!(compiled.any_literal(&text).is_some());
        }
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
            ExistencePlan::Views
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

    #[test]
    fn single_normalized_literal_uses_literal_queries() {
        let compiled = Compiled::build(vec![RuleSpec {
            process_type: ProcessType::NORMALIZE,
            id: 1,
            expression: "needle".into(),
        }])
        .unwrap();
        assert!(compiled.literal_queries());
        assert!(compiled.groups[0].single_literal_proof());
        assert!(compiled.groups[0].segments.is_empty());
    }

    #[test]
    fn identity_group_preserves_original_view_proofs() {
        use std::sync::Arc;

        use ProcessType as P;

        use crate::SimpleMatcher;

        let mut matcher = SimpleMatcher::builder()
            .add_word(P::NONE, 1, "alpha")
            .add_word(P::NORMALIZE, 1, "ALPHA")
            .add_word(P::DELETE, 1, "alpha")
            .add_word(P::DELETE, 2, "a-b")
            .add_word(P::NORMALIZE, 3, "beta|alpha")
            .add_word(P::NONE, 4, "ab|ba")
            .add_word(P::VARIANT_NORM | P::NORMALIZE, 5, "臺灣|中国")
            .build()
            .unwrap();
        let compiled = &matcher.compiled;
        assert!(compiled.identity.is_some());
        assert_eq!(compiled.input_groups("中国").len(), 1);
        for changed in ["ＡＬＰＨＡ", "a-lpha", "𠀀", &"x".repeat(65)] {
            assert_eq!(compiled.input_groups(changed).len(), compiled.groups.len());
        }
        let snapshot = |m: &SimpleMatcher, text: &str| {
            let mut ids = Vec::new();
            m.for_each_match(text, |r| {
                ids.push((r.word_id, r.word.into_owned()));
                false
            });
            ids.sort_unstable();
            let mut output = m
                .process(text)
                .into_iter()
                .map(|r| (r.word_id, r.word.into_owned()))
                .collect::<Vec<_>>();
            output.sort_unstable();
            assert_eq!(ids, output);
            assert_eq!(m.is_match(text), !ids.is_empty());
            assert_eq!(m.find_match(text).is_some(), !ids.is_empty());
            let first = m
                .find_first_match(text)
                .map(|r| (r.start, r.end, r.result.word_id, r.result.word.into_owned()));
            (ids, first)
        };
        let inputs = [
            "",
            "alpha",
            "alphaalpha",
            "ababa",
            "a-b",
            "a-lpha",
            "中国",
            "臺灣",
            "ﬃ",
            "🙂ＡＬＰＨＡ",
            "ß",
        ];
        let expected = inputs.map(|t| snapshot(&matcher, t));
        Arc::get_mut(&mut matcher.compiled).unwrap().identity = None;
        assert_eq!(expected, inputs.map(|t| snapshot(&matcher, t)));
    }

    #[test]
    fn identity_group_preserves_thresholds_guards_and_vetoes() {
        use std::sync::Arc;

        use ProcessType as P;
        let mut matcher = crate::SimpleMatcher::builder()
            .add_word(P::NONE, 1, r"\bfoo\b&bar~stop")
            .add_word(P::NORMALIZE, 1, "aba&aba~bad")
            .add_word(P::DELETE, 2, "a-b&ab~cancel")
            .add_word(P::DELETE, 3, "中|字&文~错")
            .build()
            .unwrap();
        assert!(matcher.compiled.identity.is_some());
        assert_eq!(matcher.compiled.input_groups("ababa").len(), 1);
        let snapshot = |m: &crate::SimpleMatcher, text: &str| {
            let mut words = m
                .process(text)
                .into_iter()
                .map(|r| r.word.into_owned())
                .collect::<Vec<_>>();
            words.sort();
            let first = m
                .find_first_match(text)
                .map(|r| (r.start, r.end, r.result.word.into_owned()));
            (words, first, m.is_match(text))
        };
        let inputs = [
            "ababa",
            "ababaBAD",
            "中文",
            "错中文",
            "a-b",
            "a-bcancel",
            "foo bar",
            "foobar",
            "ababa stop",
        ];
        let expected = inputs.map(|s| snapshot(&matcher, s));
        Arc::get_mut(&mut matcher.compiled).unwrap().identity = None;
        assert_eq!(expected, inputs.map(|s| snapshot(&matcher, s)));
    }

    #[test]
    fn one_pipeline_does_not_build_an_identity_group() {
        use ProcessType as P;
        for process in [P::NORMALIZE, P::DELETE, P::DELETE | P::NORMALIZE] {
            let matcher = crate::SimpleMatcher::builder()
                .add_word(process, 1, "a-b&beta")
                .add_word(process, 2, "beta")
                .build()
                .unwrap();
            assert!(matcher.compiled.identity.is_none());
        }
    }
}
