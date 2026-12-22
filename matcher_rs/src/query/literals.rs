mod first;

use std::ops::ControlFlow;

pub(super) use first::visit_first_literal;

use super::seen::{Bitmap, LiteralBits, Seen};
use crate::{
    RuleId,
    compiler::{Compiled, LiteralHit, PackedRules, PlainIndex},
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

#[inline(never)]
fn visit_plain(
    rules: &PackedRules,
    text: &str,
    bitmap: &mut Bitmap,
    emit: &mut dyn FnMut(RuleId, std::ops::Range<usize>),
) {
    // Pattern indices are dense. Each has one fixed literal, so its first
    // end is also its first start and both output shapes share deduplication.
    if rules.len() <= 64
        && let PlainIndex::Search { index, .. } = &rules.scan
    {
        let mut missing = u64::MAX >> (64 - rules.len());
        let _: ControlFlow<()> = index.exhaustive(text, |id, span| {
            let bit = 1u64 << id;
            if missing & bit != 0 {
                missing &= !bit;
                emit(rules.id(id), span);
                if missing == 0 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
        return;
    }
    let mut seen = Seen::new(rules.len(), bitmap);
    let mut delivered = 0;
    let hit = |id, span| {
        if seen.insert(id) {
            delivered += 1;
            emit(rules.id(id), span);
            if delivered == rules.len() {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    };
    let _ = match &rules.scan {
        PlainIndex::Split(s) => s.visit(rules, text, hit),
        PlainIndex::Prefix(prefix) => prefix.visit(rules, text, hit),
        PlainIndex::Search {
            index,
            ascii: Some(ascii),
            ..
        } if text.len() >= crate::search::MIN_BLOCK_BYTES => index.visit_mixed(ascii, text, hit),
        PlainIndex::Search { index, .. } => index.exhaustive(text, hit),
    };
}

impl Compiled {
    pub(crate) fn plain_positions(
        &self,
        text: &str,
        rules: &PackedRules,
        bits: &mut LiteralBits,
        output: &mut Vec<crate::Match>,
    ) {
        visit_plain(rules, text, &mut bits.rules, &mut |id, span| {
            output.push(crate::Match {
                id,
                start: span.start,
                end: span.end,
            });
        });
    }

    pub(crate) fn any_literal(&self, text: &str) -> Option<RuleId> {
        if let Some(rules) = self.plain_rules() {
            return match &rules.scan {
                PlainIndex::Split(s) => s.any(rules, text),
                PlainIndex::Prefix(prefix) => prefix.first(rules, text).map(|hit| hit.id),
                PlainIndex::Search { index, early, .. } => early
                    .as_ref()
                    .map_or_else(|| index.first_pattern(text), |i| i.any(index, text))
                    .map(|id| rules.id(id)),
            };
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
        let rule = if self.shared_literal_views() {
            self.any_literal_group::<true>(text)
        } else {
            self.any_literal_group::<false>(text)
        };
        rule.map(|id| rules[id].id())
    }

    pub(crate) fn any_literal_group<const SHARE: bool>(&self, text: &str) -> Option<usize> {
        let mut shared = None;
        self.query_groups(text).find_map(|group| {
            if group.single_literal_proof() {
                return group.literal_exists(text).then(|| group.rules[0].0);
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
                    let found = group.first_literal_rule(&view);
                    scratch.projection.text.recycle(view);
                    found
                })
            } else {
                pipeline.with_literal_view(text, |view| group.first_literal_rule(view))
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
            if text.len() >= crate::search::MIN_BLOCK_BYTES
                && rules.len() > 64
                && let PlainIndex::Search { index, .. } = &rules.scan
                && let Some(blocks) = index.plain_blocks(text)
            {
                let mut seen = Seen::new(rules.len(), &mut bits.rules);
                let mut remaining = rules.len();
                let _ = blocks.visit_ids(|id| {
                    if seen.insert(id) {
                        output.push(rules.id(id));
                        remaining -= 1;
                        if remaining == 0 {
                            return ControlFlow::Break(());
                        }
                    }
                    ControlFlow::Continue(())
                });
                return;
            }
            return visit_plain(rules, text, &mut bits.rules, &mut |id, _| output.push(id));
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
                let mut visit = |hit: LiteralHit<'_>, _| {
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
                            group.visit_literal_hits::<true, _>(view, &mut visit)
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
                    group.visit_literal_hits::<true, _>(view, visit)
                });
            }
            if delivered == rule_count {
                return;
            }
        }
    }
}
