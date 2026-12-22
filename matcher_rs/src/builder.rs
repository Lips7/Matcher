use std::{borrow::Cow, sync::Arc};

use crate::{
    Matcher, MatcherError, RuleId, RuleKind, Transform,
    compiler::{Compiled, RuleSpec},
};

pub struct MatcherBuilder<'a> {
    rules: Vec<RuleSpec<'a>>,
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
    pub fn add_rule(
        mut self,
        id: RuleId,
        transform: Transform,
        expression: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            kind: RuleKind::Expression,
            transform,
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
        transform: Transform,
        literal: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            kind: RuleKind::Literal,
            id,
            transform,
            text: literal.into(),
        });
        self
    }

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
