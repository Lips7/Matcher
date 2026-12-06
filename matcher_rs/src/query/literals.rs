//! Query plans for dictionaries whose rules each need one unconditional hit.

use std::ops::{ControlFlow, Range};

use crate::{
    PositionedMatch, RuleMatch,
    compiler::{Compiled, PositionPlan},
    search::Index,
    views::ProcessType,
};

fn positional_literal_range(
    index: &Index,
    pipeline: ProcessType,
    text: &str,
    plan: PositionPlan,
) -> Option<Range<usize>> {
    const PREFIX_BYTES: usize = 64;
    let full = || {
        let view = pipeline.projected(text);
        index
            .first_literal(&view.text)
            .map(|span| view.original(span))
    };

    match plan {
        PositionPlan::Full => full(),
        PositionPlan::Prefix if text.len() > PREFIX_BYTES => {
            let mut end = PREFIX_BYTES;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let prefix = pipeline.projected(&text[..end]);
            index
                .first_literal(&prefix.text)
                .map(|span| prefix.original(span))
                .or_else(full)
        }
        PositionPlan::Resume if text.len() > PREFIX_BYTES => {
            let mut end = PREFIX_BYTES;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            let mut prefix = pipeline.projected(&text[..end]);
            if let Some(span) = index.first_literal(&prefix.text) {
                Some(prefix.original(span))
            } else {
                prefix.resume_one_stage(pipeline, text, end);
                index
                    .first_literal(&prefix.text)
                    .map(|span| prefix.original(span))
            }
        }
        PositionPlan::Prefix | PositionPlan::Resume => full(),
        PositionPlan::General => unreachable!("general queries do not use positional plans"),
    }
}

#[derive(Default)]
pub(crate) struct LiteralBits {
    rules: Vec<u64>,
    facts: Vec<u64>,
}

// Most sparse queries prove only a few rules. Use a small inline set and
// acquire a reusable bitmap when the set fills.
struct Seen<'a> {
    len: usize,
    inline: [usize; 8],
    used: usize,
    bitmap: &'a mut Vec<u64>,
}

impl<'a> Seen<'a> {
    fn new(len: usize, bitmap: &'a mut Vec<u64>) -> Self {
        Self {
            len,
            inline: [0; 8],
            used: 0,
            bitmap,
        }
    }

    fn insert(&mut self, id: usize) -> bool {
        if self.used > self.inline.len() {
            return mark(self.bitmap, id);
        }
        if self.inline[..self.used].contains(&id) {
            return false;
        }
        if let Some(next) = self.inline.get_mut(self.used) {
            *next = id;
            self.used += 1;
            return true;
        }

        self.bitmap.clear();
        self.bitmap.resize(self.len.div_ceil(64), 0);
        for id in self.inline {
            mark(self.bitmap, id);
        }
        self.used += 1;
        mark(self.bitmap, id)
    }
}

#[inline]
fn mark(bits: &mut [u64], id: usize) -> bool {
    let word = &mut bits[id / 64];
    let bit = 1 << (id % 64);
    let fresh = *word & bit == 0;
    *word |= bit;
    fresh
}

impl Compiled {
    pub(crate) fn any_literal(&self, text: &str) -> Option<RuleMatch<'_>> {
        self.groups.iter().find_map(|group| {
            if group.single_literal_proof(text.len()) {
                return self.indexes[group.index]
                    .is_match_in_view(group.pipeline, text)
                    .then(|| self.rules[group.rules[0]].matching());
            }
            let view = group.pipeline.apply(text);
            let result = group.visit_literal_hits(&self.indexes[group.index], &view, |hit, _| {
                ControlFlow::Break(
                    hit.rules()
                        .next()
                        .expect("an indexed literal serves a rule"),
                )
            });
            result.break_value().map(|rule| self.rules[rule].matching())
        })
    }

    pub(crate) fn all_literals<'a>(
        &'a self,
        text: &str,
        bits: &mut LiteralBits,
        output: &mut Vec<RuleMatch<'a>>,
    ) {
        if let [group] = self.groups.as_slice()
            && group.single_literal_proof(text.len())
        {
            let found = if group.pipeline == ProcessType::DELETE {
                self.indexes[group.index].is_match_in_delete_view(text)
            } else {
                self.indexes[group.index].is_match_in_view(group.pipeline, text)
            };
            if found {
                output.extend(group.rules.iter().map(|&id| self.rules[id].matching()));
            }
            return;
        }
        let mut seen = Seen::new(self.rules.len(), &mut bits.rules);
        for group in &self.groups {
            if group.single_literal_proof(text.len()) {
                let found = if group.pipeline == ProcessType::DELETE {
                    self.indexes[group.index].is_match_in_delete_view(text)
                } else {
                    self.indexes[group.index].is_match_in_view(group.pipeline, text)
                };
                if found {
                    output.extend(
                        group
                            .rules
                            .iter()
                            .copied()
                            .filter(|&id| seen.insert(id))
                            .map(|id| self.rules[id].matching()),
                    );
                }
                continue;
            }
            let view = group.pipeline.apply(text);
            let mut facts = Seen::new(group.fact_limits.len(), &mut bits.facts);
            let _: ControlFlow<()> =
                group.visit_literal_hits(&self.indexes[group.index], &view, |hit, _| {
                    if hit.fact.is_none_or(|id| facts.insert(id)) {
                        output.extend(
                            hit.rules()
                                .filter(|&id| seen.insert(id))
                                .map(|id| self.rules[id].matching()),
                        );
                    }
                    ControlFlow::Continue(())
                });
        }
    }

    pub(crate) fn first_literal(&self, text: &str) -> Option<PositionedMatch<'_>> {
        if let [group] = self.groups.as_slice()
            && group.pipeline == ProcessType::NONE
            && group.single_literal_proof(text.len())
        {
            return self.indexes[group.index]
                .first_literal(text)
                .map(|range| PositionedMatch {
                    rule: self.rules[group.rules[0]].matching(),
                    range,
                });
        }
        let mut best: Option<(Range<usize>, usize)> = None;
        for group in &self.groups {
            if self.position_plan != PositionPlan::General
                && group.single_literal_proof(text.len())
                && group.pipeline.one_stage()
                // Resume would materialize the whole ASCII normalization
                // suffix after a prefix miss; the general first-query path
                // can stream this common no-op transformation more cheaply.
                && !(group.pipeline == ProcessType::NORMALIZE && text.is_ascii())
            {
                let range = positional_literal_range(
                    &self.indexes[group.index],
                    group.pipeline,
                    text,
                    self.position_plan,
                );
                if let Some(range) = range {
                    let id = group.rules[0];
                    if best.as_ref().is_none_or(|(prior, rule)| {
                        (range.start, range.end, id) < (prior.start, prior.end, *rule)
                    }) {
                        best = Some((range, id));
                    }
                }
                continue;
            }
            let view = group.pipeline.projected(text);
            let _: ControlFlow<()> =
                group.visit_literal_hits(&self.indexes[group.index], &view.text, |hit, span| {
                    // Subscribers are compiled in canonical rule order.
                    // Every subscriber has the same proof range here.
                    let id = hit
                        .rules()
                        .next()
                        .expect("an indexed literal serves a rule");
                    let range = view.original(span);
                    if best.as_ref().is_none_or(|(prior, rule)| {
                        (range.start, range.end, id) < (prior.start, prior.end, *rule)
                    }) {
                        best = Some((range, id));
                    }
                    ControlFlow::Continue(())
                });
        }
        best.map(|(range, id)| PositionedMatch {
            rule: self.rules[id].matching(),
            range,
        })
    }
}
