use std::{borrow::Cow, sync::Arc};

use crate::{
    Matcher, MatcherError, RuleId, RuleKind, Transform,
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

impl Matcher {
    pub fn builder<'a>() -> MatcherBuilder<'a> {
        MatcherBuilder::new()
    }
}
