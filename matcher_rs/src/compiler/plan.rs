//! Choose shortcuts for existence checks and evidence collection independently.

use super::{AnchorPlan, Group, Rule, RuleMasks};
use crate::{
    syntax::{Segment, UNCONDITIONAL},
    views::{ProcessType, SharedPrefixes},
};

#[derive(Clone, Copy)]
pub(super) enum ExistencePlan {
    General,
    OriginalLiteral,
    Views,
    SharedViews,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum EvaluationPlan {
    Literals,
    Direct,
    SingleVeto(Box<str>),
    Anchored(Box<AnchorPlan>),
    Masked(Box<RuleMasks>),
    General,
}

impl ExistencePlan {
    pub(super) fn build(
        groups: &[Group],
        literal_exists: bool,
        shared_prefixes: &SharedPrefixes,
    ) -> Self {
        let original_literal_exists = groups.len() == 1
            && groups[0].pipeline == ProcessType::NONE
            && groups[0].dispatch.len() == 1
            && (literal_exists
                || groups[0]
                    .guarded_rules
                    .as_ref()
                    .is_some_and(|guards| guards.contains(&UNCONDITIONAL)));
        if original_literal_exists {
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
        }
    }
}

impl EvaluationPlan {
    pub(super) fn build(
        groups: &[Group],
        rules: &[Rule],
        parsed: &[Vec<Segment>],
        literal_exists: bool,
        has_vetoes: bool,
    ) -> Self {
        if literal_exists {
            EvaluationPlan::Literals
        } else if groups.len() == 1 && !has_vetoes {
            EvaluationPlan::Direct
        } else if let [rule] = rules
            && rule.process_type == ProcessType::NONE
            && let [veto] = &parsed[0][rule.positive..]
            && veto.threshold == 1
            && let [term] = veto.alternatives.as_slice()
            && term.guard == UNCONDITIONAL
        {
            EvaluationPlan::SingleVeto(term.literal.as_str().into())
        } else if let [group] = groups
            && let Some(plan) = group.anchor_plan()
        {
            EvaluationPlan::Anchored(Box::new(plan))
        } else if let [group] = groups
            && let Some(plan) = group.rule_masks()
        {
            EvaluationPlan::Masked(Box::new(plan))
        } else {
            EvaluationPlan::General
        }
    }
}
