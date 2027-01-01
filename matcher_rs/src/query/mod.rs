//! Dispatch a query against the compiled dictionary and any remaining rules.
mod anchors;
pub(crate) mod batch;
mod evaluate;
mod frontier;
mod joined;
mod literals;
mod position;
mod scratch;
mod stream;

use crate::{Match, RuleId, Transform, compiler::Compiled};
use scratch::{Bitmap, LiteralBits, Scratch, Seen};
use std::{cell::RefCell, ops::ControlFlow};

#[derive(Clone, Copy)]
pub(crate) enum Goal {
    Witness,
    Ids,
    // Distinct from Ids. A witness with pending vetoes also needs a
    // complete scan, but still reads the ordinary nomination list.
    MaskedIds,
    First,
    Positions,
}

impl Goal {
    fn needs_positions(self) -> bool {
        matches!(self, Self::First | Self::Positions)
    }
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
    static LITERAL_BITS: RefCell<LiteralBits> = RefCell::new(LiteralBits::default());
}

fn contains_veto(text: &str, needle: &str) -> bool {
    memchr::memchr(needle.as_bytes()[0], text.as_bytes()).is_some_and(|start| {
        memchr::memmem::find(&text.as_bytes()[start..], needle.as_bytes()).is_some()
    })
}

impl Compiled {
    // No projection, local anchor or alternative view competes with the
    // expression scan. The ID path has already checked local rule masks.
    fn raw_expression(&self) -> Option<&crate::compiler::Group> {
        let [group] = self.groups.as_slice() else {
            return None;
        };
        (group.pipeline == Transform::NONE
            && !group.literal_only()
            && group.local_anchors().is_none())
        .then_some(group)
    }

    // A single fixed-width pattern arrives in source order. Its first
    // occurrence and the one reaching the threshold delimit the proof.
    fn raw_threshold(&self, text: &str) -> ControlFlow<Option<Match>> {
        let [group] = self.groups.as_slice() else {
            return ControlFlow::Continue(());
        };
        let [row] = group.targets.as_slice() else {
            return ControlFlow::Continue(());
        };
        let [segment] = &**row else {
            return ControlFlow::Continue(());
        };
        if group.rules.len() != 1 {
            return ControlFlow::Continue(());
        }
        if group.pipeline != Transform::NONE
            || !matches!(group.index, crate::search::Index::Literal { .. })
        {
            return ControlFlow::Continue(());
        }
        let mut count = 0;
        let mut start = 0;
        let hit = group.visit(text, |_, span| {
            if count == 0 {
                start = span.start;
            }
            count += 1;
            if count == segment.threshold {
                ControlFlow::Break(Match {
                    id: self.general_rules()[group.rules[0].0].id(),
                    start,
                    end: span.end,
                })
            } else {
                ControlFlow::Continue(())
            }
        });
        ControlFlow::Break(hit.break_value())
    }

    fn competing(&self) -> Option<&Self> {
        self.plain_rules()?.competing()
    }

    pub(crate) fn is_match(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if let Some(found) = self.literal_exists(text) {
            return found || self.competing().is_some_and(|m| m.is_match(text));
        }
        SCRATCH.with_borrow_mut(|scratch| self.any_rule(text, scratch).is_some())
    }

    pub(crate) fn find_any(&self, text: &str) -> Option<RuleId> {
        if text.is_empty() {
            return None;
        }
        if self.literal_queries() {
            return self
                .any_literal(text)
                .or_else(|| self.competing()?.find_any(text));
        }
        SCRATCH.with_borrow_mut(|scratch| self.any(text, scratch))
    }

    pub(crate) fn append_match_ids(&self, text: &str, output: &mut Vec<RuleId>) {
        if text.is_empty() {
            return;
        }
        if self.try_short_ids(text, output) {
            return;
        }
        if self.literal_queries() {
            let start = output.len();
            LITERAL_BITS.with_borrow_mut(|bits| self.all_literals(text, bits, output));
            if let Some(rules) = self.plain_rules()
                && let Some(extra) = rules.remaining_after(output.len() > start)
            {
                extra.append_match_ids(text, output);
            }
            return;
        }
        SCRATCH.with_borrow_mut(|scratch| self.all(text, scratch, output));
    }

    pub(crate) fn find(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            return None;
        }
        if self.literal_queries() {
            // The aligned plan owns every rule. Only packed dictionaries
            // can have a competing matcher to check after a literal hit.
            if let Some(answer) = self.short_first(text) {
                return answer;
            }
            let first = self.first_literal(text);
            let Some(extra) = self.competing() else {
                return first;
            };
            let text = if let Some(hit) = first
                && let [group] = extra.groups.as_slice()
                && group.literal_only()
                && group.pipeline == crate::Transform::NORMALIZE
            {
                group.competing_prefix(text, hit.start, hit.end)
            } else {
                text
            };
            return first
                .into_iter()
                .chain(extra.find(text))
                .min_by_key(|m| (m.start, m.end, m.id));
        }
        SCRATCH.with_borrow_mut(|scratch| self.first(text, scratch))
    }

    pub(crate) fn append_find_all(&self, text: &str, output: &mut Vec<Match>) {
        if text.is_empty() {
            return;
        }
        if self.try_short_positions(text, output) {
            return;
        }
        // A single rule has at most one proof to return. Dispatch before
        // borrowing scratch so transformed literals can use their first-hit scan.
        if self.rule_count() == 1 {
            output.extend(self.find(text));
        } else if let Some(rules) = self.plain_rules() {
            let start = output.len();
            LITERAL_BITS.with_borrow_mut(|bits| {
                rules.plain_positions(text, bits, output);
            });
            if let Some(extra) = rules.remaining_after(output.len() > start) {
                extra.append_find_all(text, output);
            }
        } else if self.independent_literals() {
            self.independent_positions(text, output);
        } else if let Some(plan) = self.folded_literals(text) {
            plan.collect(text, &mut |hit| output.push(hit));
        } else {
            SCRATCH.with_borrow_mut(|scratch| self.all_positions(text, scratch, output));
        }
    }
}
