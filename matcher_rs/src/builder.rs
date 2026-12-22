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
        mut self,
        id: RuleId,
        transform: impl Into<u16>,
        expression: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            kind: RuleKind::Expression,
            transform: Transform(transform.into()),
            id,
            text: expression.into(),
        });
        self
    }

    /// Treat all characters as text, including operators and braces.
    #[must_use]
    pub fn add_literal(
        mut self,
        id: RuleId,
        transform: impl Into<u16>,
        literal: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            kind: RuleKind::Literal,
            id,
            transform: Transform(transform.into()),
            text: literal.into(),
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
