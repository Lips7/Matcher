//! Stop on the first unconditional proof. The chosen ID need not be the earliest.
use std::ops::ControlFlow;

use crate::{
    RuleId,
    compiler::{Compiled, ExistencePlan, Group},
    views::Transform,
};
use aho_corasick::dfa::DFA;

impl Compiled {
    pub(crate) fn any_literal(&self, text: &str) -> Option<RuleId> {
        if let Some(rules) = self.plain_rules() {
            return rules.any_id(text);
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

    fn any_literal_group<const SHARE: bool>(&self, text: &str) -> Option<usize> {
        let mut shared = None;
        self.query_groups(text).find_map(|group| {
            if group.single_literal_proof() {
                return group.literal_exists(text).then(|| group.rules[0].0);
            }
            if let Some(dfa) = group.normalize_id_dfa(text) {
                return group.first_normalized_rule(dfa, text);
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
    fn any_view_rule(&self, text: &str) -> Option<usize> {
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

    fn paired_literal_rule(&self, text: &str) -> Option<usize> {
        let groups = self.input_groups(text, None);
        let [delete, normalize] = groups else {
            return None;
        };
        let (d, n) = delete.paired_dfas(normalize)?;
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
        if let Some(dfa) = self.normalize_id_dfa(text) {
            return self.first_normalized_rule(dfa, text).is_some();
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

    fn first_normalized_rule(&self, dfa: &DFA, text: &str) -> Option<usize> {
        Transform::scan_normalize_ids(dfa, text, |pattern| {
            ControlFlow::Break(self.first_subscriber(pattern).0)
        })
        .break_value()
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
