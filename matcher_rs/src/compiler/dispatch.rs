//! Translate pattern hits into rule or segment subscribers.
use std::ops::{ControlFlow, Range};

use super::{Group, LiteralHit, LiteralSubscriber, RuleIndex};
use crate::syntax::{Guard, UNCONDITIONAL, boundary};

impl LiteralHit<'_> {
    pub(crate) fn rules(&self) -> impl Iterator<Item = RuleIndex> + '_ {
        self.subscribers
            .iter()
            .copied()
            .map(LiteralSubscriber::rule)
    }
}

impl Group {
    pub(crate) fn presence_only(&self) -> bool {
        self.unguarded && self.uncounted
    }

    // Keep the buffered DFA for denser full blocks. The positional proof
    // horizon is only valid in the absence of this start-order plan.
    #[inline]
    pub(crate) fn independent_starts(&self, text: &str) -> Option<&crate::search::Quads> {
        self.quads
            .as_deref()
            .filter(|plan| text.len() < crate::search::MIN_BLOCK_BYTES || plan.sparse())
    }

    #[inline]
    pub(crate) fn independent_evidence<B>(
        &self,
        text: &str,
        early: bool,
        mut deliver: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if let Some(plan) = self.independent_starts(text) {
            return plan.visit(&self.index, text, early, &mut deliver);
        }
        self.index.evidence(text, early, deliver)
    }

    pub(crate) fn literal_count(&self) -> usize {
        self.literal_count
    }

    // Bits address the selected view's dense local ordinals. Even a
    // reduced ASCII view can contain high global rule indices.
    #[inline]
    pub(crate) fn literal_masks(&self) -> Option<(&[u64], u64)> {
        (!self.literal_masks.is_empty()).then(|| {
            let full = u64::MAX >> (64 - self.rules.len());
            (&*self.literal_masks, full)
        })
    }

    pub(crate) fn single_subscribers(&self) -> Option<&[LiteralSubscriber]> {
        (self.subscribers.len() == self.literal_count()).then_some(&self.subscribers)
    }

    pub(crate) fn postings(&self, pattern: usize) -> &[LiteralSubscriber] {
        if self.posting_offsets.is_empty() {
            std::slice::from_ref(&self.subscribers[pattern])
        } else {
            &self.subscribers[self.posting_offsets[pattern]..self.posting_offsets[pattern + 1]]
        }
    }

    pub(crate) fn pattern_rules(&self, pattern: usize) -> impl Iterator<Item = RuleIndex> + '_ {
        self.postings(pattern)
            .iter()
            .copied()
            .map(LiteralSubscriber::rule)
    }

    #[inline]
    pub(crate) fn direct_hit(
        &self,
        facts: &super::facts::Facts,
        pattern: usize,
    ) -> Option<RuleIndex> {
        self.targets[pattern][0].direct_hit(facts)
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
        LiteralHit {
            subscribers: self.postings(pattern),
            fact: self
                .route_slots
                .get(pattern)
                .copied()
                .flatten()
                .map(|i| i.get() - 1),
        }
    }

    pub(crate) fn first_subscriber(&self, pattern: usize) -> RuleIndex {
        self.postings(pattern)[0].rule()
    }

    #[inline]
    pub(crate) fn dispatch<B>(
        &self,
        text: &str,
        pattern: usize,
        span: &Range<usize>,
        mut record: impl FnMut(&super::Evidence) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut class = None;
        for target in &*self.targets[pattern] {
            if target.guard == UNCONDITIONAL
                || target.guard & *class.get_or_insert_with(|| boundary::class(text, span)) != 0
            {
                record(target)?;
            }
        }
        ControlFlow::Continue(())
    }

    pub(crate) fn visit<B>(
        &self,
        text: &str,
        mut record: impl FnMut(&super::Evidence, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.index.occurrences(text, |pattern, span| {
            self.dispatch(text, pattern, &span, |target| record(target, &span))
        })
    }
}

impl super::Evidence {
    #[inline]
    pub(crate) fn direct_hit(&self, facts: &super::facts::Facts) -> Option<RuleIndex> {
        self.direct_owner
            .then(|| RuleIndex(facts.nominees(self.fact).next().unwrap()))
    }
}
