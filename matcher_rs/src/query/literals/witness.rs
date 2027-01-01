//! Stop on the first unconditional proof. The chosen ID need not be the earliest.
use crate::query::stream::Goal;
use std::ops::ControlFlow;

use crate::search::Dfa;
use crate::{
    RuleId,
    compiler::{Compiled, ExistencePlan, Group},
    views::Transform,
};

impl Compiled {
    pub(crate) fn any_literal(&self, text: &str) -> Option<RuleId> {
        if let Some(rules) = self.plain_rules() {
            return rules.any_id(text);
        }
        if let Some(answer) =
            self.aligned_witness(text, |group, pattern| group.postings(pattern)[0].id)
        {
            return answer;
        }
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && group.pipeline == Transform::NONE
            && group.single_literal_proof()
        {
            return group
                .index
                .is_match(text)
                .then(|| rules[group.rules[0].0].id());
        }
        self.any_view_rule(text).map(|id| rules[id].id())
    }

    #[inline]
    fn aligned_witness<T>(
        &self,
        text: &str,
        proof: impl FnOnce(&Group, usize) -> T,
    ) -> Option<Option<T>> {
        if !self.aligned_literal_plan() {
            return None;
        }
        let group = &self.groups[0];
        if text.len() >= crate::search::MIN_BLOCK_BYTES {
            // Folded spellings can still require a non-ASCII scalar.
            if group.ascii_folded && self.ascii_literal_view().is_none() {
                return None;
            }
            return Some(group.document_witness(text)?.map(|id| proof(group, id)));
        }
        if group.ascii_folded
            && (group.folded_starts.is_some() || group.stream_index().is_some())
            && let Some(dfa) = group.index.dfa()
        {
            // Both plans require ASCII spellings. A folded source hit
            // survives normalization even on a mixed row. An edit can
            // still create a hit before the first source candidate.
            let input = match &group.folded_starts {
                Some(probe) => probe.suffix(text),
                None => Some(text),
            };
            let hit = input
                .and_then(|input| {
                    // A late candidate may leave too little input for
                    // independent lanes to amortize their overlap.
                    if dfa.can_split(input.len()) {
                        // Give a spelling at the candidate one full
                        // chance to finish before starting other lanes.
                        group.index.probe_any(input, dfa.max_pattern_len())
                    } else {
                        group.index.first_pattern(input)
                    }
                })
                .or_else(|| group.folded_miss(dfa, text));
            return Some(hit.map(|id| proof(group, id)));
        }
        self.short_answer(text, None, |row| {
            let group = row.group;
            let pattern = if let Some(index) = row.index {
                group.normalized_pattern(index, text).unwrap_or_else(|_| {
                    group
                        .pipeline
                        .with_literal_view(text, |view| group.index.any_pattern(view))
                })
            } else {
                group.index.any_pattern(text)
            };
            pattern.map(|id| proof(group, id))
        })
    }

    fn any_literal_group<const SHARE: bool>(&self, text: &str) -> Option<usize> {
        let mut shared = None;
        self.query_groups(text, None, true).find_map(|group| {
            if group.single_literal_proof() {
                return group.literal_exists(text).then(|| group.rules[0].0);
            }
            if let Some(dfa) = group.stream_dfa(text, Goal::Ids) {
                return group.first_normalized_rule(dfa, text);
            }
            if !SHARE && let Some(answer) = group.normalized_answer(text) {
                return answer;
            }
            if let Some(rule) = group.early_literal_rule(text) {
                return Some(rule);
            }
            let pipeline = group.search_pipeline(text);
            if SHARE {
                let shared = shared.get_or_insert_with(|| {
                    crate::views::SharedViews::new(text, self.shared_prefixes)
                });
                crate::query::SCRATCH.with_borrow_mut(|scratch| {
                    let view = shared.apply(pipeline, &mut scratch.projection.text);
                    let found = group.any_literal_rule(&view);
                    scratch.projection.text.recycle(view);
                    found
                })
            } else {
                pipeline.with_literal_view(text, |view| group.any_literal_rule(view))
            }
        })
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
            ExistencePlan::Views => {
                if let Some(answer) = self.aligned_witness(text, |_, _| ()) {
                    return Some(answer.is_some());
                }
                Some(
                    self.query_groups(text, None, true)
                        .any(|group| group.literal_exists(text)),
                )
            }
        }
    }

    fn any_view_rule(&self, text: &str) -> Option<usize> {
        if matches!(self.existence_plan, ExistencePlan::SharedViews) {
            return self.any_literal_group::<true>(text);
        }
        let Some((delete, normalize, d, n)) = self.stream_pair(text) else {
            return self.any_literal_group::<false>(text);
        };
        // Pattern numbers are local to the reporting dictionary. Keep
        // both subscriber tables out of the transition loop.
        #[inline(never)]
        fn witness(d: &Dfa, n: &Dfa, input: &str) -> Option<(Transform, usize)> {
            Transform::scan_pair::<false, _>(d, n, input, |stage, pattern, _, _, _| {
                ControlFlow::Break((stage, pattern))
            })
            .break_value()
        }
        let scan = |input: &str| {
            let (stage, pattern) = witness(d, n, input)?;
            let group = if stage == Transform::DELETE {
                delete
            } else {
                normalize
            };
            Some(group.first_subscriber(pattern).0)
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
        [delete, normalize].into_iter().find_map(|g| {
            g.search_pipeline(text)
                .with_literal_view(text, |view| g.any_literal_rule(view))
        })
    }
}

impl Group {
    // Caller must prove all rules are unconditional literals. A prefix miss
    // says nothing about matches crossing the cut.
    fn early_literal_rule(&self, text: &str) -> Option<usize> {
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
        if let Some(dfa) = self.stream_dfa(text, Goal::Ids) {
            return self.first_normalized_rule(dfa, text).is_some();
        }
        if let Some(answer) = self.normalized_answer(text) {
            return answer.is_some();
        }
        if self.early_literal_rule(text).is_some() {
            return true;
        }
        if self.romanized_tokens().is_some() {
            return self.any_literal_rule(text).is_some();
        }
        let pipeline = self.search_pipeline(text);
        match self
            .index
            .probe_view(pipeline, text, self.single_literal_proof())
        {
            ControlFlow::Break(found) => found,
            ControlFlow::Continue(rest) => {
                pipeline.with_literal_view(rest, |view| self.index.is_match(view))
            }
        }
    }

    fn normalized_answer(&self, text: &str) -> Option<Option<usize>> {
        let (index, offset) = self.normalized_literal_start(text)?;
        self.normalized_pattern(index, &text[offset..])
            .ok()
            .map(|hit| hit.map(|id| self.first_subscriber(id).0))
    }

    pub(in crate::query) fn folded_miss(&self, dfa: &Dfa, text: &str) -> Option<usize> {
        let (prefix, _) = crate::views::folded_parts(text)?;
        let tail = self.witness_tail(text, prefix.len());
        Transform::scan_normalize_ids(dfa, tail, ControlFlow::Break).break_value()
    }

    // A whole-document ASCII test can cost more than an early hit.
    // Preserve selective starts and switch to projection only at an edit.
    #[inline(never)]
    fn document_witness(&self, text: &str) -> Option<Option<usize>> {
        if self.pipeline == Transform::NONE {
            return Some(self.index.any_pattern(text));
        }
        if self.ascii_folded {
            // A prefix hit survives every later edit. Preserve streaming
            // on mixed documents instead of preflighting the entire tail.
            let prefix = text.get(..64).filter(|s| s.is_ascii())?;
            if let Some(hit) = self.index.any_pattern(prefix) {
                return Some(Some(hit));
            }
            return Some(if let Some(dfa) = self.stream_dfa(text, Goal::Ids) {
                let tail = self.witness_tail(text, prefix.len());
                Transform::scan_normalize_ids(dfa, tail, ControlFlow::Break).break_value()
            } else {
                // Preserve the full input for the parallel block scanner.
                self.search_pipeline(text)
                    .with_literal_view(text, |view| self.index.any_pattern(view))
            });
        }
        let (index, offset) = self.normalized_literal_start(text)?;
        Some(self.scalar_witness(index, &text[offset..]))
    }

    // All participating scalars in the proved prefix preserved their
    // width. Retain the last possible start of a word crossing the cut.
    fn witness_tail<'a>(&self, text: &'a str, cut: usize) -> &'a str {
        let start = text.floor_char_boundary(cut.saturating_sub(self.index.max_pattern_len() - 1));
        &text[start..]
    }

    fn scalar_witness(&self, index: &crate::search::Normalized, text: &str) -> Option<usize> {
        match self.normalized_pattern(index, text) {
            Ok(hit) => hit,
            Err(cut) => {
                let tail = self.witness_tail(text, cut);
                let probe = |input: &str| {
                    self.pipeline
                        .with_literal_view(input, |view| self.index.any_pattern(view))
                };
                if tail.len() >= crate::search::MIN_BLOCK_BYTES
                    && let Some(hit) = probe(&tail[..tail.floor_char_boundary(64)])
                {
                    return Some(hit);
                }
                probe(tail)
            }
        }
    }

    #[inline]
    fn normalized_pattern(
        &self,
        index: &crate::search::Normalized,
        text: &str,
    ) -> Result<Option<usize>, usize> {
        match index.scan(&self.index, text, |id, _| ControlFlow::Break(id)) {
            ControlFlow::Break(id) => Ok(Some(id)),
            ControlFlow::Continue(None) => Ok(None),
            ControlFlow::Continue(Some(cut)) => Err(cut),
        }
    }

    fn first_normalized_rule(&self, dfa: &Dfa, text: &str) -> Option<usize> {
        Transform::scan_normalize_ids(dfa, text, ControlFlow::Break)
            .break_value()
            .map(|pattern| self.first_subscriber(pattern).0)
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
}

#[cfg(test)]
#[path = "../../../tests/unit/query/witness.rs"]
mod tests;
