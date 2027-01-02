//! Translate pattern hits into rule or segment subscribers.
use std::{
    num::NonZeroUsize,
    ops::{ControlFlow, Range},
};

use super::{Group, LiteralSubscriber, RuleIndex};
use crate::{
    search::{Index, Literal},
    syntax::{Guard, UNCONDITIONAL, boundary},
};

// Only common, unguarded spellings get a counter. Pattern numbers
// are sparse, but scratch needs just one slot per registered spelling.
#[derive(Default)]
pub(crate) struct RouteLimits {
    slots: Vec<Option<NonZeroUsize>>,
    thresholds: Vec<u32>,
}

impl RouteLimits {
    // Register in pattern order. Fanout counts subscriptions before
    // merging, while the limit must cover every distinct target.
    pub(super) fn register(&mut self, pattern: usize, fanout: usize, targets: &[super::Evidence]) {
        if fanout < super::SHARED_FACT_FANOUT || targets.iter().any(|e| e.guard != UNCONDITIONAL) {
            return;
        }
        debug_assert!(pattern >= self.slots.len());
        self.thresholds.push(
            targets
                .iter()
                .map(|e| e.threshold)
                .max()
                .expect("nonempty posting list"),
        );
        self.slots.resize(pattern, None);
        self.slots.push(NonZeroUsize::new(self.thresholds.len()));
    }

    pub(crate) fn len(&self) -> usize {
        self.thresholds.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.thresholds.is_empty()
    }

    #[inline]
    pub(crate) fn get(&self, pattern: usize) -> Option<(usize, u32)> {
        let slot = self.slots.get(pattern)?.as_ref()?.get() - 1;
        Some((slot, self.thresholds[slot]))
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

    pub(crate) fn guarded_single_literal(&self) -> Option<(&Literal, &[Guard])> {
        let guards = self.guarded_rules.as_deref()?;
        let Index::Literal(literal) = &self.index else {
            return None;
        };
        Some((literal, guards))
    }

    pub(crate) fn first_subscriber(&self, pattern: usize) -> RuleIndex {
        self.postings(pattern)[0].rule()
    }

    // For a folded hit with source offsets, compare the original spelling
    // when remapped. A stable key only needs the ASCII case check.
    #[inline]
    pub(crate) fn exact_spelling(&self, text: &str, pattern: usize, span: Range<usize>) -> bool {
        match self.raw_words.get(pattern) {
            Some(Some(word)) => &text[span] == word.as_ref(),
            _ => !text.as_bytes()[span].iter().any(u8::is_ascii_uppercase),
        }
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

    pub(crate) fn visit_literal<B>(
        &self,
        literal: &Literal,
        text: &str,
        mut record: impl FnMut(&super::Evidence, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        literal
            .occurrences(text)
            .try_for_each(|span| self.dispatch(text, 0, &span, |target| record(target, &span)))
    }
}

impl super::Evidence {
    #[inline]
    pub(crate) fn direct_hit(&self, facts: &super::facts::Facts) -> Option<RuleIndex> {
        self.direct_owner
            .then(|| RuleIndex(facts.nominees(self.fact).next().unwrap()))
    }
}
