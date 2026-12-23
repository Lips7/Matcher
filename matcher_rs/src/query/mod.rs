//! Dispatch a query against the compiled dictionary and any remaining rules.
pub(crate) mod batch;
mod evaluate;
mod literals;
mod position;
mod scratch;
pub(crate) mod stream;

use crate::{Match, RuleId, compiler::Compiled};
use scratch::{Bitmap, LiteralBits, Scratch, Seen};
use std::cell::RefCell;

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
    static LITERAL_BITS: RefCell<LiteralBits> = RefCell::new(LiteralBits::default());
}

/// Drop the current thread's reusable query storage before a diagnostic pass.
#[cfg(feature = "instrumentation")]
pub fn clear_scratch() {
    SCRATCH.with_borrow_mut(|s| *s = Scratch::new());
    LITERAL_BITS.with_borrow_mut(|b| *b = LiteralBits::default());
}

fn contains_veto(text: &str, needle: &str) -> bool {
    memchr::memchr(needle.as_bytes()[0], text.as_bytes()).is_some_and(|start| {
        memchr::memmem::find(&text.as_bytes()[start..], needle.as_bytes()).is_some()
    })
}

impl Compiled {
    fn competing(&self) -> Option<&Self> {
        let rules = self.plain_rules()?;
        if rules.covered {
            None
        } else {
            rules.remainder.as_deref()
        }
    }

    pub(crate) fn is_match(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if let Some(found) = self.literal_exists(text) {
            observe!(LiteralQueries);
            return found || self.competing().is_some_and(|m| m.is_match(text));
        }
        self.any_nonempty(text).is_some()
    }

    pub(crate) fn find_any(&self, text: &str) -> Option<RuleId> {
        if text.is_empty() {
            return None;
        }
        self.any_nonempty(text)
    }

    fn any_nonempty(&self, text: &str) -> Option<RuleId> {
        if self.literal_queries() {
            observe!(LiteralQueries);
            return self
                .any_literal(text)
                .or_else(|| self.competing()?.find_any(text));
        }
        observe!(GeneralQueries);
        SCRATCH.with_borrow_mut(|scratch| self.any(text, scratch))
    }

    pub(crate) fn append_match_ids(&self, text: &str, output: &mut Vec<RuleId>) {
        if text.is_empty() {
            return;
        }
        if self.literal_queries() {
            observe!(LiteralQueries);
            let start = output.len();
            LITERAL_BITS.with_borrow_mut(|bits| self.all_literals(text, bits, output));
            if let Some(rules) = self.plain_rules()
                && let Some(extra) = &rules.remainder
                && (!rules.covered || output.len() > start)
            {
                extra.append_match_ids(text, output);
            }
            return;
        }
        observe!(GeneralQueries);
        SCRATCH.with_borrow_mut(|scratch| self.all(text, scratch, output));
    }

    pub(crate) fn find(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            return None;
        }
        if self.literal_queries() {
            observe!(LiteralQueries);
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
        observe!(GeneralQueries);
        SCRATCH.with_borrow_mut(|scratch| self.first(text, scratch))
    }

    pub(crate) fn append_find_all(&self, text: &str, output: &mut Vec<Match>) {
        if text.is_empty() {
            return;
        }
        // A single rule has at most one proof to return. Dispatch before
        // borrowing scratch so transformed literals can use their first-hit scan.
        if self.rule_count() == 1 {
            output.extend(self.find(text));
        } else if let Some(rules) = self.plain_rules() {
            observe!(LiteralQueries);
            let start = output.len();
            LITERAL_BITS.with_borrow_mut(|bits| {
                rules.plain_positions(text, bits, output);
            });
            if let Some(extra) = &rules.remainder
                && (!rules.covered || output.len() > start)
            {
                extra.append_find_all(text, output);
            }
        } else if self.independent_literals() {
            observe!(LiteralQueries);
            self.independent_positions(text, output);
        } else {
            observe!(GeneralQueries);
            SCRATCH.with_borrow_mut(|scratch| self.all_positions(text, scratch, output));
        }
    }
}
