use std::ops::{ControlFlow, Range};

use aho_corasick::dfa::DFA;

use super::{Compiled, Group, GroupPlan, LiteralHit, RuleIndex};
use crate::{
    syntax::{Guard, UNCONDITIONAL, boundary},
    views::Transform,
};

impl Compiled {
    pub(super) fn paired_literal_rule(&self, text: &str) -> Option<usize> {
        let groups = self.input_groups(text, None);
        let [delete, normalize] = groups else {
            return None;
        };
        let d = delete
            .index
            .dfa()
            .expect("StreamPair requires a Delete DFA");
        let n = normalize
            .index
            .dfa()
            .expect("StreamPair requires a Normalize DFA");
        let scan = |input: &str| {
            Transform::scan_pair::<false, _>(d, n, input, |stage, pattern, _, _, _| {
                let group = if stage == Transform::DELETE {
                    delete
                } else {
                    normalize
                };
                ControlFlow::Break(group.first_subscriber(pattern).0)
            })
            .break_value()
        };

        // Probe before classifying the whole input. An ASCII prefix miss
        // still needs a full scan because either view may match across it.
        let (prefix, rest) = text.split_at(text.floor_char_boundary(64));
        if !prefix.is_ascii() {
            return scan(text);
        }
        if let Some(rule) = scan(prefix) {
            return Some(rule);
        }
        if !rest.is_ascii() {
            return scan(text);
        }
        groups.iter().find_map(|g| {
            g.search_pipeline(text)
                .with_literal_view(text, |view| g.any_literal_rule(view))
        })
    }

    #[cfg(feature = "parallel")]
    pub(crate) fn raw_witness(&self) -> bool {
        if let Some(rules) = self.plain_rules() {
            return rules.covered || rules.remainder.is_none();
        }
        matches!(self.groups.as_slice(), [group] if group.pipeline == Transform::NONE
            && matches!(group.plan, GroupPlan::DirectMajority))
    }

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
    pub(crate) fn literal_count(&self) -> usize {
        self.dispatch.len()
    }

    #[inline]
    pub(crate) fn search_pipeline(&self, text: &str) -> Transform {
        if self.romanized_tokens().is_some()
            || (self.ascii_folded && text.is_ascii())
            || (self.emoji_inert && !crate::views::emoji_deletion(text))
        {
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
            GroupPlan::Literals(_)
                | GroupPlan::SingleLiteral(_)
                | GroupPlan::Shift(_)
                | GroupPlan::Stream
        )
    }

    // Existence needs only one hit. For all IDs, require non-ASCII
    // evidence near the midpoint and in a separate part of the input.
    pub(crate) fn normalize_id_dfa<const ANY: bool>(&self, text: &str) -> Option<&DFA> {
        if self.pipeline != Transform::NORMALIZE
            || !matches!(self.plan, GroupPlan::Stream)
            || text.len() < crate::search::MIN_BLOCK_BYTES
        {
            return None;
        }
        let bytes = text.as_bytes();
        let mid = bytes.len() / 2;
        let enough = if ANY {
            !bytes[mid..mid + 128].is_ascii()
        } else {
            let quarter = bytes.len() / 4;
            let last_quarter = bytes.len() - quarter;
            !bytes[mid..mid + 64].is_ascii()
                && (!bytes[quarter..quarter + 64].is_ascii()
                    || !bytes[last_quarter..last_quarter + 64].is_ascii())
        };
        if !enough {
            return None;
        }
        self.index.dfa()
    }

    pub(crate) fn first_normalized_rule(&self, dfa: &DFA, text: &str) -> Option<usize> {
        Transform::scan_normalize_ids(dfa, text, |pattern| {
            ControlFlow::Break(self.first_subscriber(pattern).0)
        })
        .break_value()
    }

    // A Stream plan proves that the DFA only contains ASCII literals.
    fn stream_index(&self) -> Option<&DFA> {
        if matches!(self.plan, GroupPlan::Stream) {
            self.index.dfa()
        } else {
            None
        }
    }

    // Adjacent literal groups can share one traversal. Inspect the next
    // group only for Delete so other groups keep lazy input selection.
    pub(crate) fn stream_pair<'a>(
        &'a self,
        groups: &mut std::iter::Peekable<impl Iterator<Item = &'a Group>>,
    ) -> Option<(&'a Group, &'a DFA, &'a DFA)> {
        if self.pipeline != Transform::DELETE {
            return None;
        }
        let &next = groups.peek()?;
        if next.pipeline != Transform::NORMALIZE {
            return None;
        }
        Some((next, self.stream_index()?, next.stream_index()?))
    }

    pub(crate) fn stream_dfa<const FIRST: bool>(&self, text: &str) -> Option<&DFA> {
        let dfa = self.stream_index()?;
        let normalize = self.pipeline == Transform::NORMALIZE;
        if normalize && text.is_ascii() {
            return None;
        }
        // A clean ASCII run favors the existing lane scanner. Sampling
        // affects only the choice of plan, never which bytes it searches.
        let mid = text.len() / 2;
        if text.len() >= crate::search::MIN_BLOCK_BYTES
            && let Some(sample) = text.get(mid..mid + 128)
            && sample.is_ascii()
            && ((normalize && !FIRST) || (!normalize && Transform::unchanged_by_delete(sample)))
        {
            return None;
        }
        Some(dfa)
    }

    pub(crate) fn shift(&self, text: &str) -> Option<&crate::views::Shift> {
        match &self.plan {
            GroupPlan::Shift(plan) if self.pipeline == Transform::DELETE || !text.is_ascii() => {
                Some(plan)
            }
            _ => None,
        }
    }

    // The next group can share decoding only when its own plan accepts
    // this input. Leave other views in the iterator for normal evaluation.
    pub(crate) fn scan_shifts<'a, T>(
        &'a self,
        text: &str,
        groups: &mut std::iter::Peekable<impl Iterator<Item = &'a Group>>,
        resolve: impl Fn(Transform, &str, usize, usize) -> T,
        mut hit: impl FnMut(&Group, usize, T),
    ) -> bool {
        let Some(plan) = self.shift(text) else {
            return false;
        };
        if let Some(&next) = groups.peek()
            && let Some(other) = next.shift(text)
        {
            groups.next();
            crate::views::Shift::scan(
                [plan, other],
                text,
                false,
                resolve,
                &mut |i, pattern, proof| hit([self, next][i], pattern, proof),
            );
        } else {
            crate::views::Shift::scan([plan], text, false, resolve, &mut |_, pattern, proof| {
                hit(self, pattern, proof)
            });
        }
        true
    }

    pub(crate) fn pattern_rules(&self, pattern: usize) -> impl Iterator<Item = RuleIndex> + '_ {
        self.subscribers[self.dispatch[pattern].clone()]
            .iter()
            .map(|s| self.rules[s.target])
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

    pub(crate) fn earliest_source_literal(&self, text: &str) -> Option<(usize, usize, usize)> {
        let mapped = self
            .romanized_tokens()
            .and_then(|tokens| tokens.hits(text).next());
        let prefix = mapped
            .as_ref()
            .map_or(text, |(span, _)| &text[..span.start]);
        self.index.earliest_pattern(prefix).or_else(|| {
            let (span, mut mask) = mapped?;
            // All terms in this scalar tie on both endpoints.
            let mut winner = mask.trailing_zeros() as usize;
            while mask & (mask - 1) != 0 {
                mask &= mask - 1;
                let other = mask.trailing_zeros() as usize;
                if self.first_subscriber(other).0 < self.first_subscriber(winner).0 {
                    winner = other;
                }
            }
            Some((span.start, span.end, winner))
        })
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
            .with_literal_view(prefix, |view| self.any_literal_rule(view))
    }

    pub(crate) fn literal_exists(&self, text: &str) -> bool {
        if let Some(token) = self.romanized_token() {
            return self.index.is_match(text) || token.find(text).is_some();
        }
        if self.pipeline == Transform::NONE {
            return self.index.is_match(text);
        }
        if let Some(dfa) = self.normalize_id_dfa::<true>(text) {
            return self.first_normalized_rule(dfa, text).is_some();
        }
        if self.early_literal_rule(text).is_some() {
            return true;
        }
        if self.romanized_tokens().is_some() {
            return self.any_literal_rule(text).is_some();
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

    // Enumerate exact hits without applying guards. The compiler must
    // prove that all subscribers have one unconditional positive segment.
    #[inline]
    pub(crate) fn visit_literal_hits<const ALL: bool, B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(LiteralHit<'_>, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut visit = |pattern: usize, span| on_hit(self.literal_hit(pattern), span);
        if let Some(tokens) = self.romanized_tokens() {
            // A mapped scalar separates ASCII runs. Merge in source order
            // so the first proof of a shared posting remains authoritative.
            let mut from = 0;
            for (span, mut mask) in tokens.hits(text) {
                if span.start > from {
                    self.index.group_hits(&text[from..span.start], |id, r| {
                        visit(id, from + r.start..from + r.end)
                    })?;
                }
                from = span.end;
                while mask != 0 {
                    visit(mask.trailing_zeros() as usize, span.clone())?;
                    mask &= mask - 1;
                }
            }
            self.index.group_hits(&text[from..], |id, r| {
                visit(id, from + r.start..from + r.end)
            })
        } else if ALL {
            self.index.group_hits(text, visit)
        } else {
            self.index.occurrences(text, visit)
        }
    }

    #[inline]
    pub(crate) fn any_literal_rule(&self, text: &str) -> Option<usize> {
        self.index
            .any_pattern(text)
            .or_else(|| {
                self.romanized_tokens()?
                    .hits(text)
                    .next()
                    .map(|(_, mask)| mask.trailing_zeros() as usize)
            })
            .map(|id| self.first_subscriber(id).0)
    }

    #[inline]
    fn subscriber_rule(&self, posting: super::Subscriber) -> RuleIndex {
        let local = match self.plan {
            GroupPlan::Literals(_)
            | GroupPlan::SingleLiteral(_)
            | GroupPlan::Shift(_)
            | GroupPlan::Stream => super::LocalRuleIndex(posting.target),
            GroupPlan::Local { .. } | GroupPlan::Segments | GroupPlan::DirectMajority => {
                self.segments[posting.target].local_rule
            }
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
