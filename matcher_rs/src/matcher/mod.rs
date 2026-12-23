//! Public construction and single-document queries.
mod batch;
#[cfg(feature = "serde")]
pub(crate) mod table;

use std::{borrow::Cow, sync::Arc};

use crate::{
    Match, MatcherError, Rule, RuleId, RuleKind, Transform,
    compiler::{Compiled, RuleSpec},
};

pub struct MatcherBuilder<'a> {
    pub(crate) rules: Vec<RuleSpec<'a>>,
}

impl Default for MatcherBuilder<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> MatcherBuilder<'a> {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Parse an expression with alternatives, conjunctions, vetoes and counts.
    #[must_use]
    pub fn add_expression(
        self,
        id: RuleId,
        transform: Transform,
        expression: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.push(id, transform, RuleKind::Expression, expression.into())
    }

    /// Treat all characters as text, including operators and braces.
    ///
    /// ```compile_fail
    /// matcher_rs::Matcher::builder().add_literal(1, true, "text");
    /// ```
    #[must_use]
    pub fn add_literal(
        self,
        id: RuleId,
        transform: Transform,
        literal: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.push(id, transform, RuleKind::Literal, literal.into())
    }

    // Binding input stays unvalidated until the entire dictionary is built.
    #[cfg(feature = "bindings")]
    #[doc(hidden)]
    #[must_use]
    pub fn add_raw(
        self,
        id: RuleId,
        bits: u16,
        kind: RuleKind,
        text: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.push(id, Transform(bits), kind, text.into())
    }

    fn push(
        mut self,
        id: RuleId,
        transform: Transform,
        kind: RuleKind,
        text: Cow<'a, str>,
    ) -> Self {
        self.rules.push(RuleSpec {
            id,
            transform,
            kind,
            text,
        });
        self
    }

    /// Compile valid rules. Skip conflicting IDs and invalid rules with a bounded
    /// warning on stderr. The first valid entry for each ID wins.
    /// Returns an error if no valid rule remains or index construction fails.
    pub fn build(self) -> Result<Matcher, MatcherError> {
        Ok(Matcher {
            compiled: Arc::new(Compiled::build(self.rules)?),
        })
    }
}

/// Immutable compiled rules. Clones share the compiled storage and can be used
/// concurrently. Queries reuse thread-local scratch space.
#[derive(Clone)]
pub struct Matcher {
    pub(crate) compiled: Arc<Compiled>,
}

impl std::fmt::Debug for Matcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Matcher(rules={})", self.compiled.rule_count())
    }
}

impl Matcher {
    pub fn builder<'a>() -> MatcherBuilder<'a> {
        MatcherBuilder::new()
    }

    /// Returns the original metadata for an ID, or `None` if it is unknown.
    pub fn rule(&self, id: RuleId) -> Option<Rule<'_>> {
        self.compiled.rule(id)
    }

    /// Estimated retained dictionary storage for benchmarks.
    #[cfg(feature = "diagnostics")]
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.compiled.heap_bytes()
    }

    /// Returns whether any rule is satisfied by `text`.
    pub fn is_match(&self, text: &str) -> bool {
        self.compiled.is_match(text)
    }

    /// Returns any satisfied rule ID, or `None` if no rule is satisfied.
    /// The selected ID is unspecified when several rules match.
    pub fn find_any(&self, text: &str) -> Option<RuleId> {
        self.compiled.find_any(text)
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
        self.compiled.append_match_ids(text, output);
    }

    /// Returns the earliest proof, ordered by start, then end, then rule ID.
    /// Offsets are half-open UTF-8 byte offsets in the original input.
    pub fn find(&self, text: &str) -> Option<Match> {
        self.compiled.find(text)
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
        self.compiled.append_find_all(text, output);
    }
}
