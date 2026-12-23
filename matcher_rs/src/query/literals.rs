mod first;
mod plain;

use std::ops::ControlFlow;

pub(super) use first::visit_first_literal;

use super::seen::{LiteralBits, Seen};
use crate::{
    RuleId,
    compiler::{Compiled, LiteralHit, Stream},
    views::Transform,
};

const PREFIX_BYTES: usize = 64;

impl Transform {
    // Literal queries run outside the general evaluator's scratch borrow.
    pub(crate) fn with_literal_view<R>(self, text: &str, visit: impl FnOnce(&str) -> R) -> R {
        if self == Self::NONE {
            return visit(text);
        }
        crate::matcher::SCRATCH.with_borrow_mut(|scratch| {
            let buffer = &mut scratch.projection.text;
            let view = self.apply_with(text, buffer);
            let result = visit(&view);
            buffer.recycle(view);
            result
        })
    }
}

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

    pub(crate) fn any_literal_group<const SHARE: bool>(&self, text: &str) -> Option<usize> {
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
                crate::matcher::SCRATCH.with_borrow_mut(|scratch| {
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

    pub(crate) fn all_literals(
        &self,
        text: &str,
        bits: &mut LiteralBits,
        output: &mut Vec<RuleId>,
    ) {
        if let Some(rules) = self.plain_rules() {
            return rules.all_ids(text, bits, output);
        }
        if let [group] = self.groups.as_slice()
            && group.single_literal_proof()
        {
            let found = group.literal_exists(text);
            if found {
                let rules = self.general_rules();
                output.extend(group.rules.iter().map(|&id| rules[id.0].id()));
            }
            return;
        }
        let rules = self.general_rules();
        let rule_count = rules.len();
        let mut seen = Seen::new(rule_count, &mut bits.rules);
        let mut delivered = 0usize;
        let mut groups = self.query_groups(text).peekable();
        while let Some(group) = groups.next() {
            let stream = group.exhaustive_stream::<false>(text, &mut groups);
            if let Stream::Pair(next, delete, normalize) = stream {
                let limit = delivered
                    .saturating_add(group.rules.len())
                    .saturating_add(next.rules.len())
                    .min(rule_count);
                let fact_base = group.fact_limits.len();
                let mut facts = Seen::new(fact_base + next.fact_limits.len(), &mut bits.facts);
                let _ = Transform::scan_pair::<false, _>(
                    delete,
                    normalize,
                    text,
                    |stage, pattern, _, _, _| {
                        let (owner, offset) = if stage == Transform::DELETE {
                            (group, 0)
                        } else {
                            (next, fact_base)
                        };
                        let hit = owner.literal_hit(pattern);
                        // A shared literal proves all its unconditional subscribers
                        // on the first occurrence. Fact slots are local to a group.
                        if hit.fact.is_some_and(|fact| !facts.insert(offset + fact)) {
                            return ControlFlow::Continue(());
                        }
                        for crate::compiler::RuleIndex(id) in hit.rules() {
                            if seen.insert(id) {
                                delivered += 1;
                                output.push(rules[id].id());
                            }
                        }
                        if delivered == limit {
                            return ControlFlow::Break(());
                        }
                        ControlFlow::Continue(())
                    },
                );
                if delivered == rule_count {
                    return;
                }
                continue;
            }
            // ASCII-only ID queries can compact deletions without building
            // an offset map. Keep that path and skip position recovery here.
            if (group.pipeline != Transform::DELETE || !text.is_ascii())
                && group.scan_shifts(
                    text,
                    &mut groups,
                    |_, _, _, _| (),
                    |owner, pattern, ()| {
                        for crate::compiler::RuleIndex(id) in owner.pattern_rules(pattern) {
                            if seen.insert(id) {
                                delivered += 1;
                                output.push(rules[id].id());
                            }
                        }
                    },
                )
            {
                if delivered == rule_count {
                    return;
                }
                continue;
            }
            // Shared rules may already have been delivered. This is a
            // conservative upper bound on fresh results from this group.
            let limit = delivered.saturating_add(group.rules.len()).min(rule_count);
            if group.single_literal_proof() {
                if group.literal_exists(text) {
                    for &crate::compiler::RuleIndex(id) in &group.rules {
                        if seen.insert(id) {
                            delivered += 1;
                            output.push(rules[id].id());
                        }
                    }
                }
            } else {
                let mut facts = Seen::new(group.fact_limits.len(), &mut bits.facts);
                let mut visit = |hit: LiteralHit<'_>| {
                    if hit.fact.is_none_or(|id| facts.insert(id)) {
                        for crate::compiler::RuleIndex(id) in hit.rules() {
                            if seen.insert(id) {
                                delivered += 1;
                                output.push(rules[id].id());
                            }
                        }
                        if delivered == limit {
                            return ControlFlow::Break(());
                        }
                    }
                    ControlFlow::Continue(())
                };
                if let Stream::Single(dfa) = stream {
                    observe!(FusedIdScans);
                    let _ = Transform::scan_normalize_ids(dfa, text, |pattern| {
                        visit(group.literal_hit(pattern))
                    });
                    if delivered == rule_count {
                        return;
                    }
                    continue;
                }
                if group.pipeline != Transform::NONE
                    && text.len() >= 4096
                    && group.rules.len() <= 64
                {
                    // A miss can cross the cut; the full scan retains the same
                    // evidence.
                    let prefix = &text[..text.floor_char_boundary(PREFIX_BYTES)];
                    match group
                        .search_pipeline(prefix)
                        .with_literal_view(prefix, |view| {
                            group.visit_literal_hits::<true, _>(view, |hit, _| visit(hit))
                        }) {
                        ControlFlow::Break(()) => {
                            if delivered == rule_count {
                                return;
                            }
                            continue;
                        }
                        ControlFlow::Continue(()) => {}
                    }
                }
                let _ = group.search_pipeline(text).with_literal_view(text, |view| {
                    group.visit_literal_hits::<true, _>(view, |hit, _| visit(hit))
                });
            }
            if delivered == rule_count {
                return;
            }
        }
    }
}
