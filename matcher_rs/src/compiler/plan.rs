use super::{AnchorPlan, Compiled, CompiledRule, Group, RuleMasks};
use crate::{
    syntax::{Segment, UNCONDITIONAL},
    views::{SharedPrefixes, Transform},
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
    IndependentLiterals,
    Direct,
    SingleVeto(Box<str>),
    Anchored(Box<[AnchorPlan]>),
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
            && groups[0].pipeline == Transform::NONE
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
            && let Some(first) = groups[0].pipeline.shareable_first_stage()
            && groups
                .iter()
                .all(|group| group.pipeline.shareable_first_stage() == Some(first))
        {
            ExistencePlan::SharedViews
        } else {
            ExistencePlan::Views
        }
    }
}

impl EvaluationPlan {
    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        match self {
            Self::SingleVeto(needle) => needle.len(),
            Self::Anchored(plans) => plans.iter().map(AnchorPlan::heap_bytes).sum(),
            Self::Masked(plan) => plan.heap_bytes(),
            Self::General | Self::Literals | Self::IndependentLiterals | Self::Direct => 0,
        }
    }

    pub(super) fn build(
        groups: &[Group],
        rules: &[CompiledRule],
        parsed: &[Vec<Segment>],
        literal_exists: bool,
        has_vetoes: bool,
    ) -> Self {
        if literal_exists {
            if groups.iter().all(Group::single_literal_proof)
                && groups.iter().map(|g| g.rules.len()).sum::<usize>() == rules.len()
            {
                EvaluationPlan::IndependentLiterals
            } else {
                EvaluationPlan::Literals
            }
        } else if groups.len() == 1 && !has_vetoes {
            EvaluationPlan::Direct
        } else if let [rule] = rules
            && rule.transform == Transform::NONE
            && let [veto] = &parsed[0][rule.positive..]
            && veto.threshold == 1
            && let [term] = veto.alternatives.as_slice()
            && term.guard == UNCONDITIONAL
        {
            EvaluationPlan::SingleVeto(term.literal.as_str().into())
        // Every rule has one primary view. A companion would require
        // combining evidence (including vetoes) across groups.
        } else if groups.iter().map(|g| g.rules.len()).sum::<usize>() == rules.len()
            && let Some(plans) = groups
                .iter()
                .map(|group| group.anchor_plan(parsed))
                .collect::<Option<Box<[_]>>>()
        {
            EvaluationPlan::Anchored(plans)
        } else if let [group] = groups
            && let Some(plan) = group.rule_masks()
        {
            EvaluationPlan::Masked(Box::new(plan))
        } else {
            EvaluationPlan::General
        }
    }
}

impl Compiled {
    #[inline]
    pub(crate) fn deferred_veto(&self, text: &str) -> Option<&str> {
        match &self.evaluation_plan {
            EvaluationPlan::SingleVeto(needle) if text.len() >= 4096 => Some(needle),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn literal_queries(&self) -> bool {
        matches!(
            self.evaluation_plan,
            EvaluationPlan::Literals | EvaluationPlan::IndependentLiterals
        )
    }

    pub(crate) fn independent_literals(&self) -> bool {
        matches!(self.evaluation_plan, EvaluationPlan::IndependentLiterals)
    }

    #[inline]
    pub(crate) fn direct_proofs(&self) -> bool {
        matches!(self.evaluation_plan, EvaluationPlan::Direct)
    }

    #[inline]
    pub(crate) fn final_candidates(&self) -> bool {
        matches!(
            self.evaluation_plan,
            EvaluationPlan::Direct | EvaluationPlan::Masked(_) | EvaluationPlan::Anchored(_)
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
    pub(crate) fn anchor_plan(&self) -> Option<&[AnchorPlan]> {
        match &self.evaluation_plan {
            EvaluationPlan::Anchored(plan) => Some(plan),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn shared_literal_views(&self) -> bool {
        matches!(self.existence_plan, ExistencePlan::SharedViews)
    }

    #[inline]
    pub(crate) fn literal_exists(&self, text: &str) -> Option<bool> {
        match self.existence_plan {
            ExistencePlan::General => None,
            ExistencePlan::OriginalLiteral => Some(
                self.plain_rules()
                    .map_or_else(|| self.groups[0].index.is_match(text), |r| r.is_match(text)),
            ),
            ExistencePlan::SharedViews => Some(self.any_literal_group::<true>(text).is_some()),
            ExistencePlan::Views => Some(
                self.query_groups(text)
                    .any(|group| group.literal_exists(text)),
            ),
        }
    }
}
