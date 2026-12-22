use std::ops::{ControlFlow, Range};

use super::{Compiled, Group, GroupPlan, LiteralHit, RuleIndex};
use crate::{
    syntax::{Guard, UNCONDITIONAL, boundary},
    views::Transform,
};

impl Compiled {
    // Other views can change offsets and require cross-group tie breaking.
    pub(crate) fn direct_majority_identity(&self, text: &str) -> Option<&Group> {
        let [group] = self.groups.as_slice() else {
            return None;
        };
        (matches!(group.plan, GroupPlan::DirectMajority)
            && group.search_pipeline(text) == Transform::NONE)
            .then_some(group)
    }
}

impl LiteralHit<'_> {
    pub(crate) fn rules(&self) -> impl Iterator<Item = RuleIndex> + '_ {
        self.subscribers
            .iter()
            .map(|posting| self.group.rules[posting.target])
    }
}

impl Group {
    #[inline]
    pub(crate) fn search_pipeline(&self, text: &str) -> Transform {
        if self.ascii_folded && text.is_ascii() {
            observe!(TransformBypasses);
            Transform::NONE
        } else {
            self.pipeline
        }
    }

    #[inline]
    pub(crate) fn literal_only(&self) -> bool {
        matches!(
            self.plan,
            GroupPlan::Literals | GroupPlan::SingleLiteral | GroupPlan::Packed
        )
    }

    #[inline]
    pub(crate) fn single_literal_proof(&self) -> bool {
        matches!(self.plan, GroupPlan::SingleLiteral)
    }

    // Caller must prove all rules are unconditional literals. A prefix miss
    // says nothing about matches crossing the cut.
    pub(crate) fn early_literal_rule(&self, text: &str) -> Option<usize> {
        if self.single_literal_proof() || self.pipeline == Transform::NONE || text.len() < 4096 {
            return None;
        }
        let prefix = &text[..text.floor_char_boundary(64)];
        // ASCII-inert pipelines would scan the same prefix twice.
        if prefix.is_ascii()
            && !self
                .pipeline
                .intersects(Transform::DELETE | Transform::NORMALIZE)
        {
            return None;
        }
        self.search_pipeline(prefix)
            .with_literal_view(prefix, |view| self.first_literal_rule(view))
    }

    pub(crate) fn literal_exists(&self, text: &str) -> bool {
        if self.pipeline == Transform::NONE {
            return self.index.is_match(text);
        }
        if self.early_literal_rule(text).is_some() {
            return true;
        }
        let pipeline = self.search_pipeline(text);
        if self.single_literal_proof() && pipeline == Transform::DELETE {
            self.index.is_match_in_delete_view(text)
        } else if self.single_literal_proof() && pipeline.bits().count_ones() > 1 {
            self.index.is_match_in_fused_view(pipeline, text)
        } else {
            self.index.is_match_in_view(pipeline, text)
        }
    }

    #[inline]
    pub(crate) fn direct_hit(&self, pattern: usize) -> Option<RuleIndex> {
        observe!(DirectProbes);
        let first = self.subscribers[self.dispatch[pattern].start];
        observe!(DirectHits, usize::from(first.direct));
        first.direct.then(|| self.subscriber_rule(first))
    }

    #[inline]
    pub(crate) fn visit_direct_ids(
        &self,
        blocks: crate::search::PlainBlocks<'_>,
        mut emit: impl FnMut(RuleIndex),
    ) -> bool {
        observe!(DirectBlockAttempts);
        let mut complete = true;
        blocks.visit(|pattern| {
            for posting in &self.subscribers[self.dispatch[pattern].clone()] {
                if !posting.direct {
                    observe!(DirectBlockFallbacks);
                    complete = false;
                    return true;
                }
                emit(self.subscriber_rule(*posting));
            }
            false
        });
        complete
    }

    pub(crate) fn guarded_single_literal(&self) -> Option<&[Guard]> {
        self.guarded_rules.as_deref()
    }

    pub(crate) fn observed_guard_classes(&self, text: &str) -> Guard {
        let mut classes = 0;
        let _ = self.index.occurrences(text, |_, span| {
            classes |= boundary::class(text, &span);
            if classes & boundary::BOTH_EDGES != 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        classes
    }

    // Enumerate exact hits without applying guards. The compiler must
    // prove that all subscribers have one unconditional positive segment.
    #[inline]
    pub(crate) fn visit_literal_hits<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(LiteralHit<'_>, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let visit = |pattern: usize, span| {
            let fact = self
                .fact_slots
                .get(pattern)
                .copied()
                .flatten()
                .map(|id| id.get() - 1);
            on_hit(
                LiteralHit {
                    group: self,
                    subscribers: &self.subscribers[self.dispatch[pattern].clone()],
                    fact,
                },
                span,
            )
        };
        self.index.occurrences(text, visit)
    }

    #[inline]
    pub(crate) fn first_literal_rule(&self, text: &str) -> Option<usize> {
        self.index
            .first_pattern(text)
            .map(|id| self.first_subscriber(id).0)
    }

    #[inline]
    fn subscriber_rule(&self, posting: super::Subscriber) -> RuleIndex {
        let local = match self.plan {
            GroupPlan::Literals | GroupPlan::SingleLiteral => super::LocalRuleIndex(posting.target),
            GroupPlan::Segments | GroupPlan::DirectMajority => {
                self.segments[posting.target].local_rule
            }
            GroupPlan::Packed => unreachable!("packed indexes have no subscribers"),
        };
        self.rule_index(local)
    }

    pub(crate) fn first_subscriber(&self, pattern: usize) -> RuleIndex {
        self.subscriber_rule(self.subscribers[self.dispatch[pattern].start])
    }

    #[inline]
    pub(crate) fn visit<B>(
        &self,
        text: &str,
        on_occurrence: impl FnMut(super::SegmentIndex, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<false, B>(text, |_, _| false, on_occurrence)
    }

    #[inline]
    pub(crate) fn visit_facts<B>(
        &self,
        text: &str,
        skip: impl FnMut(usize, usize) -> bool,
        on_occurrence: impl FnMut(super::SegmentIndex, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<true, B>(text, skip, on_occurrence)
    }

    #[inline]
    fn visit_inner<const FACTS: bool, B>(
        &self,
        text: &str,
        mut skip: impl FnMut(usize, usize) -> bool,
        mut on_occurrence: impl FnMut(super::SegmentIndex, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let visit = |pattern: usize, span: Range<usize>| {
            if FACTS
                && let Some(Some(slot)) = self.fact_slots.get(pattern)
                && skip(slot.get() - 1, self.fact_limits[slot.get() - 1])
            {
                observe!(SharedFactSkips);
                return ControlFlow::Continue(());
            }
            let mut boundary = None;
            for target in &self.subscribers[self.dispatch[pattern].clone()] {
                observe!(SubscriberVisits);
                if target.guard == UNCONDITIONAL
                    || target.guard & *boundary.get_or_insert_with(|| boundary::class(text, &span))
                        != 0
                {
                    on_occurrence(super::SegmentIndex(target.target), &span)?;
                }
            }
            ControlFlow::Continue(())
        };
        self.index.occurrences(text, visit)
    }
}
