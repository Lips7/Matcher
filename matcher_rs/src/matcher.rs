use std::cell::RefCell;

use crate::{
    Match, Matcher, RuleId,
    query::{LiteralBits, Scratch},
};

thread_local! {
    pub(crate) static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
    static LITERAL_BITS: RefCell<LiteralBits> = RefCell::new(LiteralBits::default());
}

/// Drop the current thread's reusable query storage before a diagnostic pass.
#[cfg(feature = "instrumentation")]
pub fn clear_scratch() {
    SCRATCH.with_borrow_mut(|s| *s = Scratch::new());
    LITERAL_BITS.with_borrow_mut(|b| *b = LiteralBits::default());
}

impl Matcher {
    fn competing(&self) -> Option<&Matcher> {
        let rules = self.compiled.plain_rules()?;
        if rules.covered {
            None
        } else {
            rules.remainder.as_ref()
        }
    }

    /// Returns whether any rule is satisfied by `text`.
    pub fn is_match(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if let Some(found) = self.compiled.literal_exists(text) {
            observe!(LiteralQueries);
            return found || self.competing().is_some_and(|m| m.is_match(text));
        }
        self.any_nonempty(text).is_some()
    }

    /// Returns any satisfied rule ID, or `None` if no rule is satisfied.
    /// The selected ID is unspecified when several rules match.
    pub fn find_any(&self, text: &str) -> Option<RuleId> {
        if text.is_empty() {
            return None;
        }
        self.any_nonempty(text)
    }

    fn any_nonempty(&self, text: &str) -> Option<RuleId> {
        if self.compiled.literal_queries() {
            observe!(LiteralQueries);
            return self
                .compiled
                .any_literal(text)
                .or_else(|| self.competing()?.find_any(text));
        }
        observe!(GeneralQueries);
        SCRATCH.with_borrow_mut(|scratch| self.compiled.any(text, scratch))
    }

    /// Returns each satisfied rule ID once. The order is unspecified.
    pub fn match_ids(&self, text: &str) -> Vec<RuleId> {
        let mut results = Vec::new();
        self.match_ids_into(text, &mut results);
        results
    }

    /// Replaces `output` with the satisfied IDs in unspecified order.
    pub fn match_ids_into(&self, text: &str, output: &mut Vec<RuleId>) {
        output.clear();
        self.append_match_ids(text, output);
    }

    pub(crate) fn append_match_ids(&self, text: &str, output: &mut Vec<RuleId>) {
        if text.is_empty() {
            return;
        }
        if self.compiled.literal_queries() {
            observe!(LiteralQueries);
            let start = output.len();
            LITERAL_BITS.with_borrow_mut(|bits| self.compiled.all_literals(text, bits, output));
            if let Some(rules) = self.compiled.plain_rules()
                && let Some(extra) = &rules.remainder
                && (!rules.covered || output.len() > start)
            {
                extra.append_match_ids(text, output);
            }
            return;
        }
        observe!(GeneralQueries);
        SCRATCH.with_borrow_mut(|scratch| self.compiled.all(text, scratch, output));
    }

    /// Returns the earliest proof, ordered by start, then end, then rule ID.
    /// Offsets are half-open UTF-8 byte offsets in the original input.
    pub fn find(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            return None;
        }
        if self.compiled.literal_queries() {
            observe!(LiteralQueries);
            let first = self.compiled.first_literal(text);
            let Some(extra) = self.competing() else {
                return first;
            };
            // Without deletions each matching output byte accounts for
            // at most one source scalar. Include all ties at the best start.
            let text = if let Some(hit) = first
                && let [group] = extra.compiled.groups.as_slice()
                && group.literal_only()
                && group.pipeline == crate::Transform::NORMALIZE
                && crate::views::NORMALIZE_NONEMPTY
            {
                let limit = if hit.start == 0 {
                    hit.end
                } else {
                    hit.start
                        .saturating_add(group.index.max_pattern_len().saturating_mul(4))
                };
                &text[..text.floor_char_boundary(limit)]
            } else {
                text
            };
            return first
                .into_iter()
                .chain(extra.find(text))
                .min_by_key(|m| (m.start, m.end, m.id));
        }
        observe!(GeneralQueries);
        SCRATCH.with_borrow_mut(|scratch| self.compiled.first(text, scratch))
    }

    /// Returns one earliest proof per satisfied rule, in unspecified order.
    /// Each range refers to the original input.
    pub fn find_all(&self, text: &str) -> Vec<Match> {
        let mut output = Vec::new();
        self.find_all_into(text, &mut output);
        output
    }

    /// Replaces `output` with one earliest proof per satisfied rule.
    /// Proof order is unspecified.
    pub fn find_all_into(&self, text: &str, output: &mut Vec<Match>) {
        output.clear();
        self.append_find_all(text, output);
    }

    pub(crate) fn append_find_all(&self, text: &str, output: &mut Vec<Match>) {
        if text.is_empty() {
            return;
        }
        // A single rule has at most one proof to return. Dispatch before
        // borrowing scratch so transformed literals can use their first-hit scan.
        if self.compiled.rule_count() == 1 {
            output.extend(self.find(text));
        } else if let Some(rules) = self.compiled.plain_rules() {
            observe!(LiteralQueries);
            let start = output.len();
            LITERAL_BITS.with_borrow_mut(|bits| {
                self.compiled.plain_positions(text, rules, bits, output);
            });
            if let Some(extra) = &rules.remainder
                && (!rules.covered || output.len() > start)
            {
                extra.append_find_all(text, output);
            }
        } else if self.compiled.independent_literals() {
            observe!(LiteralQueries);
            self.compiled.independent_positions(text, output);
        } else {
            observe!(GeneralQueries);
            SCRATCH.with_borrow_mut(|scratch| self.compiled.all_positions(text, scratch, output));
        }
    }
}
