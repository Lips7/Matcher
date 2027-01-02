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

use crate::{
    Match, RuleId, Transform,
    compiler::{Compiled, GeneralRules, PackedRules},
};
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

impl GeneralRules {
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
        let [rule] = group.rules.as_slice() else {
            return ControlFlow::Continue(());
        };
        let crate::search::Index::Literal(literal) = &group.index else {
            return ControlFlow::Continue(());
        };
        if group.pipeline != Transform::NONE {
            return ControlFlow::Continue(());
        }
        let mut count = 0;
        let mut start = 0;
        let hit = group.visit_literal(literal, text, |_, span| {
            if count == 0 {
                start = span.start;
            }
            count += 1;
            if count == segment.threshold {
                ControlFlow::Break(Match {
                    id: self.rules[rule.0].id(),
                    start,
                    end: span.end,
                })
            } else {
                ControlFlow::Continue(())
            }
        });
        ControlFlow::Break(hit.break_value())
    }

    fn is_match(&self, text: &str) -> bool {
        !text.is_empty()
            && self.literal_exists(text).unwrap_or_else(|| {
                SCRATCH.with_borrow_mut(|scratch| self.any_rule(text, scratch).is_some())
            })
    }

    fn find_any(&self, text: &str) -> Option<RuleId> {
        if text.is_empty() {
            None
        } else if self.literal_queries() {
            self.any_literal(text)
        } else {
            SCRATCH.with_borrow_mut(|scratch| self.any(text, scratch))
        }
    }

    fn find(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            None
        } else if self.literal_queries() {
            self.short_first(text)
                .unwrap_or_else(|| self.first_literal(text))
        } else {
            SCRATCH.with_borrow_mut(|scratch| self.first(text, scratch))
        }
    }

    fn append_match_ids(&self, text: &str, output: &mut Vec<RuleId>) {
        if text.is_empty() || (self.short_literals(text) && self.try_short_ids(text, output)) {
            return;
        }
        if self.literal_queries() {
            LITERAL_BITS.with_borrow_mut(|bits| self.all_literals(text, bits, output));
        } else if !self.guarded_ids(text, output) {
            SCRATCH.with_borrow_mut(|scratch| self.all(text, scratch, output));
        }
    }

    fn append_find_all(&self, text: &str, output: &mut Vec<Match>) {
        if text.is_empty() || (self.short_literals(text) && self.try_short_positions(text, output))
        {
            return;
        }
        // Dispatch before borrowing scratch so transformed literals can
        // use their first-hit scan.
        if self.rules.len() == 1 {
            output.extend(self.find(text));
        } else if self.independent_literals() {
            self.independent_positions(text, output);
        } else if let Some(plan) = self.folded_literals(text) {
            plan.collect(text, &mut |hit| output.push(hit));
        } else {
            SCRATCH.with_borrow_mut(|scratch| self.all_positions(text, scratch, output));
        }
    }
}

impl Compiled {
    pub(crate) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::General(g) => g.is_match(text),
            Self::Packed(p) => {
                !text.is_empty()
                    && (p.any_pattern(text).is_some()
                        || p.competing().is_some_and(|g| g.is_match(text)))
            }
        }
    }

    pub(crate) fn find_any(&self, text: &str) -> Option<RuleId> {
        match self {
            Self::General(g) => g.find_any(text),
            Self::Packed(_) if text.is_empty() => None,
            Self::Packed(p) => p
                .any_pattern(text)
                .map(|i| p.id(i))
                .or_else(|| p.competing()?.find_any(text)),
        }
    }

    pub(crate) fn find(&self, text: &str) -> Option<Match> {
        match self {
            Self::General(g) => g.find(text),
            Self::Packed(p) => p.find(text),
        }
    }

    pub(crate) fn append_match_ids(&self, text: &str, output: &mut Vec<RuleId>) {
        match self {
            Self::General(g) => g.append_match_ids(text, output),
            Self::Packed(p) => p.append(
                text,
                output,
                PackedRules::all_ids,
                GeneralRules::append_match_ids,
            ),
        }
    }

    pub(crate) fn append_find_all(&self, text: &str, output: &mut Vec<Match>) {
        match self {
            Self::General(g) => g.append_find_all(text, output),
            Self::Packed(p) => p.append(
                text,
                output,
                PackedRules::plain_positions,
                GeneralRules::append_find_all,
            ),
        }
    }
}

impl PackedRules {
    // The competing prefix and its scan belong only to the packed path.
    #[inline(never)]
    fn find(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            return None;
        }
        let first = self.first_literal(text);
        let Some(extra) = self.competing() else {
            return first;
        };
        let text = if let Some(hit) = first
            && let [group] = extra.groups.as_slice()
            && group.literal_only()
            && group.pipeline == Transform::NORMALIZE
        {
            group.competing_prefix(text, hit.start, hit.end)
        } else {
            text
        };
        first
            .into_iter()
            .chain(extra.find(text))
            .min_by_key(|m| (m.start, m.end, m.id))
    }

    // Keep scratch and the scanner stack frame local to the packed path.
    #[inline(never)]
    fn append<T>(
        &self,
        text: &str,
        output: &mut Vec<T>,
        collect: impl FnOnce(&Self, &str, &mut LiteralBits, &mut Vec<T>),
        remainder: impl FnOnce(&GeneralRules, &str, &mut Vec<T>),
    ) {
        if text.is_empty() {
            return;
        }
        let start = output.len();
        LITERAL_BITS.with_borrow_mut(|bits| collect(self, text, bits, output));
        // Release the packed borrow before collecting covered or competing rules.
        if let Some(extra) = self.remaining_after(output.len() > start) {
            remainder(extra, text, output);
        }
    }
}
