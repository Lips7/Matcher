use super::{AnchorPlan, Compiled, CompiledRule, Group, GroupPlan, RuleMasks};
use crate::search::Dfa;
use crate::{
    syntax::{Parsed, UNCONDITIONAL},
    views::{SharedPrefixes, Transform},
};

#[derive(Clone, Copy)]
pub(crate) enum ExistencePlan {
    General,
    OriginalLiteral,
    Views,
    SharedViews,
    StreamPair,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum EvaluationPlan {
    Literals,
    IndependentLiterals,
    Direct,
    SingleVeto(Box<str>),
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
            && groups[0].literal_count() == 1
            && (literal_exists
                || groups[0]
                    .guarded_rules
                    .as_ref()
                    .is_some_and(|guards| guards.contains(&UNCONDITIONAL)));
        if original_literal_exists {
            ExistencePlan::OriginalLiteral
        } else if !literal_exists {
            ExistencePlan::General
        } else if let [delete, normalize] = groups
            && delete.paired_dfas(normalize).is_some()
        {
            ExistencePlan::StreamPair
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
    pub(super) fn build(
        group_count: usize,
        rules: &[CompiledRule],
        parsed: &[Parsed<'_>],
        literal_exists: bool,
        has_vetoes: bool,
    ) -> Self {
        if literal_exists {
            EvaluationPlan::Literals
        } else if group_count == 1 && !has_vetoes {
            EvaluationPlan::Direct
        } else if let [rule] = rules
            && rule.transform == Transform::NONE
            && let [veto] = &parsed[0][rule.positive..]
            && veto.threshold == 1
            && let [term] = veto.alternatives.as_slice()
            && term.guard == UNCONDITIONAL
        {
            EvaluationPlan::SingleVeto(term.literal.as_ref().into())
        } else {
            Self::General
        }
    }
}

impl Group {
    pub(crate) fn local_masks(&self) -> Option<&RuleMasks> {
        match &self.plan {
            GroupPlan::Expressions { masks, .. } => masks.as_deref(),
            _ => None,
        }
    }

    pub(crate) fn local_anchors(&self) -> Option<&AnchorPlan> {
        match &self.plan {
            GroupPlan::Expressions { anchors, .. } => anchors.as_deref(),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn literal_only(&self) -> bool {
        matches!(
            self.plan,
            GroupPlan::Literals(_)
                | GroupPlan::SingleLiteral(_)
                | GroupPlan::Shift(_)
                | GroupPlan::Stream
        )
    }

    #[inline]
    // A stream plan has one unconditional segment per rule. Equal posting
    // and rule counts therefore exclude rules with multiple alternatives.
    pub(crate) fn single_posting_literals(&self) -> bool {
        matches!(self.plan, GroupPlan::Stream) && self.subscribers.len() == self.rules.len()
    }

    #[inline]
    pub(crate) fn single_literal_proof(&self) -> bool {
        matches!(self.plan, GroupPlan::SingleLiteral(_))
    }

    pub(crate) fn romanized_token(&self) -> Option<&crate::views::RomanizedToken> {
        match &self.plan {
            GroupPlan::SingleLiteral(token) => token.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn romanized_tokens(&self) -> Option<&crate::views::RomanizedTokens> {
        match &self.plan {
            GroupPlan::Literals(tokens) => tokens.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn paired_dfas<'a>(&'a self, next: &'a Group) -> Option<(&'a Dfa, &'a Dfa)> {
        if self.pipeline != Transform::DELETE || next.pipeline != Transform::NORMALIZE {
            return None;
        }
        Some((self.stream_index()?, next.stream_index()?))
    }

    pub(crate) fn stream_index(&self) -> Option<&Dfa> {
        if matches!(self.plan, GroupPlan::Stream) {
            self.index.dfa()
        } else {
            None
        }
    }

    pub(crate) fn shift_plan(&self) -> Option<&crate::views::Shift> {
        match &self.plan {
            GroupPlan::Shift(plan) => Some(plan),
            _ => None,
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
}
