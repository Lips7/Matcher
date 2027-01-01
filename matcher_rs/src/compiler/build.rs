//! Build the general dictionary. Parsed terms borrow the input spellings
//! until every index and proof plan has been selected.
use std::collections::BTreeMap;

use super::{
    Compiled, CompiledRule, EvaluationPlan, ExistencePlan, Group, InputPlan, RuleInput, RuleSpec,
    RuleStore, SkippedRules, Starts, facts, input, plan,
};
use crate::{MatcherError, syntax, views::Transform};

type Pipelines = BTreeMap<Transform, (Vec<usize>, bool)>;

struct ParsedRules<'a> {
    rules: Vec<CompiledRule>,
    terms: Box<[syntax::Segment<'a>]>,
    accepted_suffix: Vec<usize>,
    pipelines: Pipelines,
    layout: facts::Layout,
    literal_only: bool,
    has_vetoes: bool,
}

impl<'a> ParsedRules<'a> {
    fn parse(specs: &'a [RuleSpec<'_>]) -> Result<Self, MatcherError> {
        let mut rules = Vec::with_capacity(specs.len());
        let mut parser = syntax::Parser::default();
        let mut terms = Vec::with_capacity(specs.len());
        let mut pipelines = Pipelines::new();
        let mut has_vetoes = false;
        let mut scopes = Vec::with_capacity(specs.len());
        let mut literal_only = true;
        let mut skipped = SkippedRules::default();
        // Bound the number of replacement-pool scans across the dictionary.
        let mut romanize_budget = 64;
        // Accepted ordinals equal input slots up to the first rejection.
        // Only a dictionary with holes needs an explicit suffix of slots.
        let mut accepted_suffix = Vec::new();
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
            literal_only &= syntax::is_direct(segments);
            if slot != index {
                if accepted_suffix.is_empty() {
                    accepted_suffix.reserve_exact(specs.len() - slot);
                }
                accepted_suffix.push(slot);
            }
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
        Ok(Self {
            layout: facts::Layout::new(scopes, if literal_only { 0 } else { terms.len() }),
            rules,
            terms: terms.into_boxed_slice(),
            accepted_suffix,
            pipelines,
            literal_only,
            has_vetoes,
        })
    }
}

fn build_groups(
    mut pipelines: Pipelines,
    rules: &[CompiledRule],
    parsed: &[syntax::Parsed<'_>],
    plan: &mut EvaluationPlan,
    layout: &mut facts::Layout,
) -> Result<Vec<Group>, MatcherError> {
    if let EvaluationPlan::JointFold(pipeline) = *plan {
        // Try one index before consuming any independent pipeline. Either
        // a build error or excessive fanout invalidates its fact numbering.
        let source = RuleInput {
            rules,
            parsed,
            plan,
        };
        let ids = (0..rules.len()).collect();
        if let Ok((group, _)) = Group::build(pipeline, ids, &source, false, None, layout, None)
            && plan::prefer_joint(&source, layout.max_fanout(), &group)
        {
            return Ok(vec![group]);
        }
        layout.restart();
        *plan = EvaluationPlan::General;
    }

    let source = RuleInput {
        rules,
        parsed,
        plan,
    };
    let mut groups = Vec::with_capacity(pipelines.len());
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
            Group::build(pipeline, ids, &source, shared, companion, layout, None)?;
        groups.push(group);
        if let Some(paired) = paired {
            pipelines.remove(&other);
            groups.push(paired);
        }
    }
    // A paired DELETE group can jump over an intervening VARIANT group.
    groups.sort_unstable_by_key(|g| g.pipeline);
    Ok(groups)
}

impl Compiled {
    pub(super) fn build_general(specs: Vec<RuleSpec<'_>>) -> Result<Self, MatcherError> {
        let ParsedRules {
            rules,
            terms,
            accepted_suffix,
            pipelines,
            mut layout,
            literal_only,
            has_vetoes,
        } = ParsedRules::parse(&specs)?;
        let parsed: Vec<_> = rules
            .iter()
            .enumerate()
            .map(|(i, rule)| {
                let end = rules.get(i + 1).map_or(terms.len(), |r| r.term_start);
                &terms[rule.term_start..end]
            })
            .collect();
        let mut evaluation_plan =
            EvaluationPlan::build(pipelines.len(), &rules, &parsed, literal_only, has_vetoes);
        let groups = build_groups(
            pipelines,
            &rules,
            &parsed,
            &mut evaluation_plan,
            &mut layout,
        )?;
        let source = RuleInput {
            rules: &rules,
            parsed: &parsed,
            plan: &evaluation_plan,
        };
        let shared_prefixes = crate::views::SharedPrefixes::new(groups.iter().map(|g| g.pipeline));
        let existence_plan = ExistencePlan::build(&groups, literal_only, &shared_prefixes);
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
        let evaluation_plan = evaluation_plan.specialize_literals(&groups, &input, &parsed);
        drop(parsed);
        drop(terms);

        // Store the original text only after releasing all parsed spellings.
        let mut text = String::with_capacity(rules.last().expect("accepted rule").text_end);
        let prefix = rules.len() - accepted_suffix.len();
        for slot in (0..prefix).chain(accepted_suffix) {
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
}
