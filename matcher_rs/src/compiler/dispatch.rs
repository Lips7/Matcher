//! Runtime visitation and subscriber dispatch for group indexes.

use std::ops::{ControlFlow, Range};

use super::{ALL_GUARDS_ACCEPT_CLASS, Group, LiteralHit};
use crate::{
    syntax::{Guard, UNCONDITIONAL},
    views::ProcessType,
};

impl LiteralHit<'_> {
    pub(crate) fn rules(&self) -> impl Iterator<Item = usize> + '_ {
        self.subscribers
            .iter()
            .map(|posting| self.group.rules[posting.target])
    }
}

impl Group {
    /// ASCII normalization only changes letter case and preserves byte offsets.
    /// Other inputs still use the full projection.
    #[inline]
    pub(crate) fn search_pipeline(&self, text: &str) -> ProcessType {
        if self.ascii_folded && text.is_ascii() {
            ProcessType::NONE
        } else {
            self.pipeline
        }
    }

    /// In a general dictionary, empty segments mean direct rule postings.
    pub(crate) fn literal_only(&self) -> bool {
        self.segments.is_empty()
    }

    /// Every rule needs exactly one unconditional occurrence of the sole
    /// literal in this index.
    #[inline]
    pub(crate) fn single_literal_proof(&self) -> bool {
        self.literal_proof
    }

    /// Caller must prove all rules are unconditional literals. A prefix miss
    /// says nothing about matches crossing the cut.
    pub(crate) fn early_literal_rule(&self, text: &str) -> Option<usize> {
        if self.literal_proof || self.pipeline == ProcessType::NONE || text.len() < 4096 {
            return None;
        }
        let prefix = &text[..text.floor_char_boundary(64)];
        // ASCII-inert pipelines would scan the same prefix twice.
        if prefix.is_ascii()
            && !self
                .pipeline
                .intersects(ProcessType::DELETE | ProcessType::NORMALIZE)
        {
            return None;
        }
        self.search_pipeline(prefix)
            .with_literal_view(prefix, |view| self.first_literal_rule(view))
    }

    pub(crate) fn literal_exists(&self, text: &str) -> bool {
        if self.pipeline == ProcessType::NONE {
            return self.index.is_match(text);
        }
        if self.early_literal_rule(text).is_some() {
            return true;
        }
        let pipeline = self.search_pipeline(text);
        if self.literal_proof && pipeline == ProcessType::DELETE {
            self.index.is_match_in_delete_view(text)
        } else if self.literal_proof && pipeline.bits().count_ones() > 1 {
            self.index.is_match_in_fused_view(pipeline, text)
        } else {
            self.index.is_match_in_view(pipeline, text)
        }
    }

    pub(crate) fn guarded_single_literal(&self) -> Option<&[Guard]> {
        self.guarded_rules.as_deref()
    }

    pub(crate) fn observed_guard_classes(&self, text: &str) -> Guard {
        let mut classes = 0;
        let _ = self.index.occurrences(text, |_, span| {
            classes |= check_boundaries(text.as_bytes(), &span);
            if classes & ALL_GUARDS_ACCEPT_CLASS != 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        classes
    }

    /// Enumerate exact hits without applying guards. The compiler must
    /// prove that all subscribers have one unconditional positive segment.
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
            .map(|id| self.first_subscriber(id))
    }

    pub(crate) fn first_subscriber(&self, pattern: usize) -> usize {
        self.rules[self.subscribers[self.dispatch[pattern].start].target]
    }

    #[inline]
    pub(crate) fn visit<B>(
        &self,
        text: &str,
        on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<false, B>(text, |_, _| false, on_occurrence)
    }

    #[inline]
    pub(crate) fn visit_facts<B>(
        &self,
        text: &str,
        skip: impl FnMut(usize, usize) -> bool,
        on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit_inner::<true, B>(text, skip, on_occurrence)
    }

    #[inline]
    fn visit_inner<const FACTS: bool, B>(
        &self,
        text: &str,
        mut skip: impl FnMut(usize, usize) -> bool,
        mut on_occurrence: impl FnMut(usize, &Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let visit = |pattern: usize, span: Range<usize>| {
            if FACTS
                && let Some(Some(slot)) = self.fact_slots.get(pattern)
                && skip(slot.get() - 1, self.fact_limits[slot.get() - 1])
            {
                return ControlFlow::Continue(());
            }
            let mut boundary = None;
            for target in &self.subscribers[self.dispatch[pattern].clone()] {
                if target.guard == UNCONDITIONAL
                    || target.guard
                        & *boundary.get_or_insert_with(|| check_boundaries(text.as_bytes(), &span))
                        != 0
                {
                    on_occurrence(target.target, &span)?;
                }
            }
            ControlFlow::Continue(())
        };
        self.index.occurrences(text, visit)
    }
}

#[inline]
fn word(byte: u8) -> bool {
    byte >= 128 || byte.is_ascii_alphanumeric() || byte == b'_'
}

#[inline]
fn check_boundaries(text: &[u8], span: &Range<usize>) -> Guard {
    let left = span.start == 0 || !word(text[span.start - 1]) || !word(text[span.start]);
    let right = span.end == text.len() || !word(text[span.end - 1]) || !word(text[span.end]);
    1 << (u8::from(left) | (u8::from(right) << 1))
}
