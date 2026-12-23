//! Translate pattern hits into rule or segment subscribers.
use std::ops::{ControlFlow, Range};

use super::{Group, LiteralHit, RuleIndex};
use crate::syntax::{Guard, UNCONDITIONAL, boundary};

impl LiteralHit<'_> {
    pub(crate) fn rules(&self) -> impl Iterator<Item = RuleIndex> + '_ {
        self.subscribers
            .iter()
            .map(|posting| self.group.rules[posting.target])
    }
}

impl Group {
    pub(crate) fn literal_count(&self) -> usize {
        self.dispatch.len()
    }

    pub(crate) fn pattern_rules(&self, pattern: usize) -> impl Iterator<Item = RuleIndex> + '_ {
        self.subscribers[self.dispatch[pattern].clone()]
            .iter()
            .map(|s| self.rules[s.target])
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
        blocks
            .visit_ids(|pattern| {
                for posting in &self.subscribers[self.dispatch[pattern].clone()] {
                    if !posting.direct {
                        observe!(DirectBlockFallbacks);
                        return ControlFlow::Break(());
                    }
                    emit(self.subscriber_rule(*posting));
                }
                ControlFlow::Continue(())
            })
            .is_continue()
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

    #[inline]
    pub(crate) fn literal_hit(&self, pattern: usize) -> LiteralHit<'_> {
        let fact = self
            .fact_slots
            .get(pattern)
            .copied()
            .flatten()
            .map(|id| id.get() - 1);
        LiteralHit {
            group: self,
            subscribers: &self.subscribers[self.dispatch[pattern].clone()],
            fact,
        }
    }

    #[inline]
    fn subscriber_rule(&self, posting: super::Subscriber) -> RuleIndex {
        let local = if self.literal_only() {
            super::LocalRuleIndex(posting.target)
        } else {
            self.segments[posting.target].local_rule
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
