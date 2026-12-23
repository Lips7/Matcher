use super::{AnchorPlan, Compiled, CompiledRule, Group, GroupPlan, RuleMasks};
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
    StreamPair,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum EvaluationPlan {
    Literals,
    IndependentLiterals,
    Direct,
    SingleVeto(Box<str>),
    Anchored(Box<[AnchorPlan]>),
    Masked {
        ids: Box<RuleMasks>,
        positions: Option<Box<AnchorPlan>>,
    },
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
        } else if let [delete, normalize] = groups
            && delete.pipeline == Transform::DELETE
            && normalize.pipeline == Transform::NORMALIZE
            && matches!(delete.plan, GroupPlan::Stream)
            && matches!(normalize.plan, GroupPlan::Stream)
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
    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        match self {
            Self::SingleVeto(needle) => needle.len(),
            Self::Anchored(plans) => plans.iter().map(AnchorPlan::heap_bytes).sum(),
            Self::Masked { ids, positions } => {
                ids.heap_bytes() + positions.as_deref().map_or(0, AnchorPlan::heap_bytes)
            }
            Self::General | Self::Literals | Self::IndependentLiterals | Self::Direct => 0,
        }
    }

    pub(super) fn build(
        groups: &mut [Group],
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
        } else if let [group] = groups {
            let anchors = group.anchor_plan(parsed);
            if let Some(ids) = group.rule_masks() {
                Self::Masked {
                    ids: Box::new(ids),
                    positions: anchors.map(Box::new),
                }
            } else if let Some(plan) = anchors {
                Self::Anchored(Box::new([plan]))
            } else {
                Self::General
            }
        } else {
            // A companion can supply a positive or veto in another view.
            // Leave its groups on shared evidence, even for one positive.
            let mut standalone = Vec::new();
            for (index, group) in groups.iter_mut().enumerate() {
                match group.local_plan(parsed) {
                    Some(GroupPlan::Local {
                        masks: None,
                        anchors: Some(plan),
                    }) => standalone.push((index, plan)),
                    Some(plan) => group.plan = plan,
                    None => {}
                }
            }
            // Preserve the direct result path when every group can
            // emit final anchor proofs without a general evaluation pass.
            if standalone.len() == groups.len() {
                return Self::Anchored(standalone.into_iter().map(|(_, plan)| *plan).collect());
            }
            for (index, plan) in standalone {
                groups[index].plan = GroupPlan::Local {
                    masks: None,
                    anchors: Some(plan),
                };
            }
            Self::General
        }
    }
}

impl Group {
    pub(super) fn local_plan(&self, parsed: &[Vec<Segment>]) -> Option<GroupPlan> {
        if self.literal_only() || self.has_companion {
            return None;
        }
        let masks = self.rule_masks().map(Box::new);
        let anchors = self.anchor_plan(parsed).map(Box::new);
        (masks.is_some() || anchors.is_some()).then_some(GroupPlan::Local { masks, anchors })
    }

    pub(crate) fn local_masks(&self) -> Option<&RuleMasks> {
        match &self.plan {
            GroupPlan::Local { masks, .. } => masks.as_deref(),
            _ => None,
        }
    }

    pub(crate) fn local_anchors(&self) -> Option<&AnchorPlan> {
        match &self.plan {
            GroupPlan::Local { anchors, .. } => anchors.as_deref(),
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

    #[inline]
    pub(crate) fn final_candidates(&self) -> bool {
        matches!(
            self.evaluation_plan,
            EvaluationPlan::Direct | EvaluationPlan::Masked { .. } | EvaluationPlan::Anchored(_)
        )
    }

    #[inline]
    pub(crate) fn rule_masks(&self) -> Option<&RuleMasks> {
        match &self.evaluation_plan {
            EvaluationPlan::Masked { ids, .. } => Some(ids),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn anchor_plan(&self) -> Option<&[AnchorPlan]> {
        match &self.evaluation_plan {
            EvaluationPlan::Anchored(plan) => Some(plan),
            EvaluationPlan::Masked { positions, .. } => {
                positions.as_deref().map(std::slice::from_ref)
            }
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn use_stream_pair(&self, text: &str) -> bool {
        matches!(self.existence_plan, ExistencePlan::StreamPair)
            && text.len() >= crate::search::MIN_BLOCK_BYTES
    }

    #[inline]
    pub(crate) fn any_view_rule(&self, text: &str) -> Option<usize> {
        match self.existence_plan {
            ExistencePlan::SharedViews => self.any_literal_group::<true>(text),
            ExistencePlan::StreamPair if self.use_stream_pair(text) => {
                self.paired_literal_rule(text)
            }
            _ => self.any_literal_group::<false>(text),
        }
    }

    #[inline]
    pub(crate) fn literal_exists(&self, text: &str) -> Option<bool> {
        match self.existence_plan {
            ExistencePlan::General => None,
            ExistencePlan::OriginalLiteral => Some(
                self.plain_rules()
                    .map_or_else(|| self.groups[0].index.is_match(text), |r| r.is_match(text)),
            ),
            ExistencePlan::SharedViews | ExistencePlan::StreamPair => {
                Some(self.any_view_rule(text).is_some())
            }
            ExistencePlan::Views => Some(
                self.query_groups(text)
                    .any(|group| group.literal_exists(text)),
            ),
        }
    }
}
