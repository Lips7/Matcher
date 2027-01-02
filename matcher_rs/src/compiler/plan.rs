use super::{
    AnchorPlan, CompiledRule, GeneralRules, Group, GroupPlan, InputPlan, RuleMasks,
    group::GroupMode,
};
use crate::search::{Dfa, Index, Literal};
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
    AlignedLiterals { first_positions: bool },
    Direct,
    SingleVeto(Box<str>),
    JointFold(Transform),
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

fn needs_shared_evidence(terms: Parsed<'_>) -> bool {
    terms.iter().any(|segment| {
        segment.alternatives.len() > 1 || segment.alternatives[0].guard != UNCONDITIONAL
    })
}

// Repeated terms can make independent anchors or saturating delivery
// cheaper. A guard or alternatives prevent a complete local anchor plan.
pub(super) fn prefer_joint(source: &super::RuleInput<'_>, fanout: usize, group: &Group) -> bool {
    if fanout < AnchorPlan::MIN_FANOUT {
        return true;
    }
    // Identical conditions share a single fact within a scope.
    // Only the surviving subscribers cost work per occurrence.
    if fanout >= super::SHARED_FACT_FANOUT
        && group
            .targets
            .iter()
            .any(|row| row.len() >= super::SHARED_FACT_FANOUT)
    {
        return false;
    }
    let mut blocked = [false; 2];
    for (rule, &terms) in source.rules.iter().zip(source.parsed) {
        blocked[usize::from(rule.transform.is_empty())] |= needs_shared_evidence(terms);
    }
    blocked == [true, true]
}

// A rejected replacement can still be useful alongside the original
// indexes. The two choices can therefore be available at the same time.
#[derive(Default)]
pub(super) struct FoldOptions {
    replacement: Option<Transform>,
    pub(super) combined: Option<GroupMode<'static>>,
}

pub(super) fn fold_options(rules: &[CompiledRule], parsed: &[Parsed<'_>]) -> FoldOptions {
    let Some(rule) = rules.iter().find(|r| !r.transform.is_empty()) else {
        return FoldOptions::default();
    };
    let pipeline = rule.transform;
    if pipeline.spaced() || pipeline.contains(Transform::DELETE) {
        return FoldOptions::default();
    }

    // A single joint group requires stable raw spellings. A remapped
    // full scan can verify changed spellings against the original text.
    // Bound the cost of raw verification even on long overlapping runs.
    let (mut raw, mut transformed) = (false, false);
    let mut unstable = false;
    for (rule, terms) in rules.iter().zip(parsed) {
        if rule.transform == pipeline {
            transformed |= !crate::syntax::is_direct(terms);
            continue;
        }
        if rule.transform != Transform::NONE {
            return FoldOptions::default();
        }
        for term in terms.iter().flat_map(|s| s.alternatives.iter()) {
            if term.literal.len() > crate::search::MAX_OVERLAP_PATTERN {
                return FoldOptions::default();
            }
            if !unstable && crate::views::may_change(&term.literal, pipeline.bits()) {
                unstable = true;
            }
        }
        raw |= !crate::syntax::is_direct(terms);
    }
    // Keep direct groups for early exits. Only an optional normalized
    // scan can verify changed raw spellings against the source.
    FoldOptions {
        replacement: (raw && transformed && !unstable).then_some(pipeline),
        combined: (pipeline == Transform::NORMALIZE && (raw || transformed)).then_some(
            if unstable {
                GroupMode::Remap
            } else {
                GroupMode::Ordinary
            },
        ),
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
        } else if group_count == 2
            && parsed.iter().copied().any(needs_shared_evidence)
            && let Some(pipeline) = fold_options(rules, parsed).replacement
        {
            EvaluationPlan::JointFold(pipeline)
        } else if group_count == 1 && !has_vetoes {
            EvaluationPlan::Direct
        } else if let [rule] = rules
            && rule.transform == Transform::NONE
            && let [veto] = &parsed[0][rule.positive..]
            && veto.threshold == 1
            && let [term] = &*veto.alternatives
            && term.guard == UNCONDITIONAL
        {
            EvaluationPlan::SingleVeto(term.literal.as_ref().into())
        } else {
            Self::General
        }
    }

    // These shortcuts require the final group membership and ASCII view.
    pub(super) fn specialize_literals(
        self,
        groups: &[Group],
        input: &InputPlan,
        parsed: &[Parsed<'_>],
    ) -> Self {
        if !matches!(self, Self::Literals) {
            return self;
        }
        if groups.iter().all(|g| g.single_literal().is_some())
            && groups.iter().map(|g| g.rules.len()).sum::<usize>() == parsed.len()
        {
            return Self::IndependentLiterals;
        }
        let [group] = groups else {
            return self;
        };
        if group.has_companion || !group.literal_only() || parsed.len() <= 1 {
            return self;
        }
        let single = group.single_posting_literals();
        let aligned = match group.pipeline {
            Transform::NONE => !single,
            Transform::NORMALIZE => {
                group.normalized.is_some()
                    || group.ascii_folded
                    || matches!(input, InputPlan::AsciiLiterals(_))
            }
            _ => false,
        };
        if !aligned {
            self
        } else {
            Self::AlignedLiterals {
                first_positions: single || first_positions(group, parsed),
            }
        }
    }
}

impl Group {
    pub(crate) fn local_masks(&self) -> Option<&RuleMasks> {
        if !self.unguarded {
            return None;
        }
        self.view_masks()
    }

    pub(crate) fn view_masks(&self) -> Option<&RuleMasks> {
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
    pub(crate) fn ascii_subset(&self) -> bool {
        matches!(self.plan, GroupPlan::AsciiSubset)
    }

    pub(crate) fn source_prefix(&self) -> Option<&crate::search::InStartOrder> {
        match &self.plan {
            GroupPlan::SourcePrefix(prefix) => Some(prefix),
            _ => None,
        }
    }

    pub(crate) fn literal_only(&self) -> bool {
        matches!(
            self.plan,
            GroupPlan::AsciiSubset
                | GroupPlan::SourcePrefix(_)
                | GroupPlan::Literals(_)
                | GroupPlan::SingleLiteral(_)
                | GroupPlan::Shift(_)
                | GroupPlan::Stream
        )
    }

    #[inline]
    // A literal plan has one unconditional segment per rule. Equal posting
    // and rule counts therefore exclude rules with multiple alternatives.
    pub(crate) fn single_posting_literals(&self) -> bool {
        self.literal_only() && self.subscribers.len() == self.rules.len()
    }

    pub(crate) fn local_literal_ids(&self) -> bool {
        !self.has_companion && self.single_posting_literals()
    }

    #[inline]
    pub(crate) fn single_literal(&self) -> Option<&Literal> {
        if self.single_literal_proof()
            && let Index::Literal(literal) = &self.index
        {
            Some(literal)
        } else {
            None
        }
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

impl GeneralRules {
    #[cfg(test)]
    pub(crate) fn joint_fold(&self) -> Option<&Group> {
        self.folded_proof()
            .filter(|p| !p.has_separate)
            .map(|p| p.group)
    }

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
            EvaluationPlan::Literals
                | EvaluationPlan::IndependentLiterals
                | EvaluationPlan::AlignedLiterals { .. }
        )
    }

    #[inline]
    pub(crate) fn aligned_literal_plan(&self) -> bool {
        matches!(self.evaluation_plan, EvaluationPlan::AlignedLiterals { .. })
    }

    #[inline]
    pub(crate) fn first_literal_positions(&self) -> bool {
        matches!(
            self.evaluation_plan,
            EvaluationPlan::AlignedLiterals {
                first_positions: true
            }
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

// End-ordered scans deliver longer ties first. Start-ordered probes
// deliver shorter ties first. A later interval can improve a previous
// one only if a spelling lies strictly inside another of the same rule.
// Projection preserves the order of both endpoints independently.
fn first_positions(group: &Group, parsed: &[Parsed<'_>]) -> bool {
    use std::ops::ControlFlow;
    // Bound the work of visiting unrelated suffixes and shared postings.
    let mut budget = group.posting_count;
    for (rule, segments) in parsed.iter().enumerate() {
        let words = &segments[0].alternatives;
        if words.len() == 1 {
            continue;
        }
        for word in words.iter() {
            let mut inner = word.literal.chars();
            inner.next();
            inner.next_back();
            if inner.as_str().is_empty() {
                continue;
            }
            if group
                .index
                .occurrences(inner.as_str(), |pattern, _| {
                    for id in group.pattern_rules(pattern) {
                        if id.0 == rule || budget == 0 {
                            return ControlFlow::Break(());
                        }
                        budget -= 1;
                    }
                    ControlFlow::Continue(())
                })
                .is_break()
            {
                return false;
            }
        }
    }
    true
}
