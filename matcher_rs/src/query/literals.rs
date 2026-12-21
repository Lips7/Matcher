//! Query plans for dictionaries whose rules each need one unconditional hit.

mod first;

use std::ops::ControlFlow;

pub(super) use first::visit_first_literal;

use super::seen::{LiteralBits, Seen};
use crate::{
    SimpleResult,
    compiler::{Compiled, Group, LiteralHit, PackedRules, Rule},
    search::Index,
    views::ProcessType,
};

const PREFIX_BYTES: usize = 64;

impl ProcessType {
    // Literal queries run outside the general evaluator's scratch borrow.
    pub(crate) fn with_literal_view<R>(self, text: &str, visit: impl FnOnce(&str) -> R) -> R {
        if self == Self::NONE {
            return visit(text);
        }
        crate::SCRATCH.with_borrow_mut(|scratch| {
            let buffer = &mut scratch.projection.text;
            let view = self.apply_with(text, buffer);
            let result = visit(&view);
            buffer.recycle(view);
            result
        })
    }
}

// Keep the plain scan separate from query dispatch to preserve its hot loop.
#[inline(never)]
fn visit_plain<'a>(
    index: &Index,
    rules: &'a PackedRules,
    text: &str,
    bitmap: &mut Vec<u64>,
    mut on_match: impl FnMut(SimpleResult<'a>) -> bool,
) -> bool {
    let mut seen = Seen::new(rules.len(), bitmap);
    let mut delivered = 0;
    index
        .occurrences(text, |id, _| {
            if seen.insert(id) {
                delivered += 1;
                if on_match(rules.matching(id)) {
                    return ControlFlow::Break(true);
                }
                if delivered == rules.len() {
                    return ControlFlow::Break(false);
                }
            }
            ControlFlow::Continue(())
        })
        .break_value()
        .unwrap_or(false)
}

#[inline(never)]
fn visit_small_plain<'a>(
    index: &Index,
    rules: &'a PackedRules,
    text: &str,
    mut on_match: impl FnMut(SimpleResult<'a>) -> bool,
) -> bool {
    // Plain pattern IDs are dense packed indices; the caller guarantees 2..=64
    // rules.
    let mut missing = u64::MAX >> (64 - rules.len());
    index
        .occurrences(text, |id, _| {
            let bit = 1u64 << id;
            if missing & bit != 0 {
                missing &= !bit;
                if on_match(rules.matching(id)) {
                    return ControlFlow::Break(true);
                }
                if missing == 0 {
                    return ControlFlow::Break(false);
                }
            }
            ControlFlow::Continue(())
        })
        .break_value()
        .unwrap_or(false)
}

impl Compiled {
    // Each rule is registered in its primary group, then optionally in a
    // different companion. With one group, local and global order coincide.
    // A single unconditional pattern therefore proves the entire rule store.
    #[inline]
    fn single_literal_group(&self) -> Option<&Group> {
        match self.groups.as_slice() {
            [group] if group.single_literal_proof() => Some(group),
            _ => None,
        }
    }

    pub(crate) fn any_literal(&self, text: &str) -> Option<SimpleResult<'_>> {
        if let Some(rules) = self.plain_rules() {
            return self.groups[0]
                .index
                .first_pattern(text)
                .map(|id| rules.matching(id));
        }
        let rules = self.general_rules();
        if let Some(group) = self.single_literal_group()
            && group.pipeline == ProcessType::NONE
        {
            return group.index.is_match(text).then(|| rules[0].matching());
        }
        let rule = if self.shared_literal_views() {
            self.any_literal_group::<true>(text)
        } else {
            self.any_literal_group::<false>(text)
        };
        rule.map(|id| rules[id].matching())
    }

    pub(crate) fn any_literal_group<const SHARE: bool>(&self, text: &str) -> Option<usize> {
        let mut shared = None;
        self.query_groups(text).find_map(|group| {
            if group.single_literal_proof() {
                return group.literal_exists(text).then(|| group.rules[0]);
            }
            if let Some(rule) = group.early_literal_rule(text) {
                return Some(rule);
            }
            let pipeline = group.search_pipeline(text);
            if SHARE {
                let shared = shared.get_or_insert_with(|| {
                    crate::views::SharedViews::new(text, self.shared_prefixes)
                });
                crate::SCRATCH.with_borrow_mut(|scratch| {
                    let view = shared.apply(pipeline, &mut scratch.projection.text);
                    let found = group.first_literal_rule(&view);
                    scratch.projection.text.recycle(view);
                    found
                })
            } else {
                pipeline.with_literal_view(text, |view| group.first_literal_rule(view))
            }
        })
    }

    pub(crate) fn all_literals<'a>(
        &'a self,
        text: &str,
        bits: &mut LiteralBits,
        output: &mut Vec<SimpleResult<'a>>,
    ) {
        if let Some(rules) = self.plain_rules()
            && let Some(blocks) = rules
                .exhaustive_index(&self.groups[0].index)
                .plain_blocks(text)
        {
            let mut seen = Seen::new(rules.len(), &mut bits.rules);
            let mut delivered = 0;
            blocks.visit(|id| {
                if seen.insert(id) {
                    output.push(rules.matching(id));
                    delivered += 1;
                }
                delivered == rules.len()
            });
            return;
        }
        if let Some(group) = self.single_literal_group() {
            if group.literal_exists(text) {
                output.extend(self.general_rules().iter().map(Rule::matching));
            }
            return;
        }
        self.visit_literal_groups(text, bits, |result| {
            output.push(result);
            false
        });
    }

    /// Delivers each matching rule once, stopping as soon as the visitor asks.
    pub(crate) fn for_each_literal<'a>(
        &'a self,
        text: &str,
        bits: &mut LiteralBits,
        mut on_match: impl FnMut(SimpleResult<'a>) -> bool,
    ) -> bool {
        if let Some(group) = self.single_literal_group() {
            // One literal proves every distinct rule in the only group.
            return group.literal_exists(text)
                && self
                    .general_rules()
                    .iter()
                    .any(|rule| on_match(rule.matching()));
        }
        self.visit_literal_groups(text, bits, on_match)
    }

    fn visit_literal_groups<'a>(
        &'a self,
        text: &str,
        bits: &mut LiteralBits,
        mut on_match: impl FnMut(SimpleResult<'a>) -> bool,
    ) -> bool {
        if let Some(rules) = self.plain_rules() {
            if rules.len() <= 64 {
                return visit_small_plain(&self.groups[0].index, rules, text, on_match);
            }
            return visit_plain(
                &self.groups[0].index,
                rules,
                text,
                &mut bits.rules,
                on_match,
            );
        }
        let rules = self.general_rules();
        let rule_count = rules.len();
        let mut seen = Seen::new(rule_count, &mut bits.rules);
        let mut delivered = 0usize;
        for group in self.query_groups(text) {
            // Shared rules may already have been delivered. This is a
            // conservative upper bound on fresh results from this group.
            let limit = delivered.saturating_add(group.rules.len()).min(rule_count);
            if group.single_literal_proof() {
                if group.literal_exists(text) {
                    for &id in &group.rules {
                        if seen.insert(id) {
                            delivered += 1;
                            if on_match(rules[id].matching()) {
                                return true;
                            }
                        }
                    }
                }
            } else {
                let mut facts = Seen::new(group.fact_limits.len(), &mut bits.facts);
                let mut visit = |hit: LiteralHit<'_>, _| {
                    if hit.fact.is_none_or(|id| facts.insert(id)) {
                        for id in hit.rules() {
                            if seen.insert(id) {
                                delivered += 1;
                                if on_match(rules[id].matching()) {
                                    return ControlFlow::Break(true);
                                }
                            }
                        }
                        if delivered == limit {
                            return ControlFlow::Break(false);
                        }
                    }
                    ControlFlow::Continue(())
                };
                if group.pipeline != ProcessType::NONE
                    && text.len() >= 4096
                    && group.rules.len() <= 64
                {
                    // A miss can cross the cut; the full scan retains the same
                    // evidence.
                    let prefix = &text[..text.floor_char_boundary(PREFIX_BYTES)];
                    match group
                        .search_pipeline(prefix)
                        .with_literal_view(prefix, |view| {
                            group.visit_literal_hits(view, &mut visit)
                        }) {
                        ControlFlow::Break(true) => return true,
                        ControlFlow::Break(false) => {
                            if delivered == rule_count {
                                return false;
                            }
                            continue;
                        }
                        ControlFlow::Continue(()) => {}
                    }
                }
                let result = group
                    .search_pipeline(text)
                    .with_literal_view(text, |view| group.visit_literal_hits(view, visit));
                if let ControlFlow::Break(true) = result {
                    return true;
                }
            }
            if delivered == rule_count {
                return false;
            }
        }
        false
    }
}
