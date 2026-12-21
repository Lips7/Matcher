use std::{borrow::Cow, collections::HashMap, sync::Arc};

use crate::{
    Matcher, MatcherError, RuleId, Transform,
    compiler::{Compiled, RuleSpec},
};

pub type RuleTable<'a> = HashMap<Transform, HashMap<RuleId, &'a str>>;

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

    #[must_use]
    pub fn add_rule(
        mut self,
        id: RuleId,
        transform: Transform,
        expression: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            transform,
            id,
            expression: expression.into(),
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

    pub fn new<'a, I, S1, S2>(
        table: &'a HashMap<Transform, HashMap<RuleId, I, S1>, S2>,
    ) -> Result<Self, MatcherError>
    where
        I: AsRef<str> + 'a,
    {
        let mut builder = MatcherBuilder::new();
        for (&transform, bucket) in table {
            let transform = Transform::checked(transform.bits())?;
            for (&id, expression) in bucket {
                builder = builder.add_rule(id, transform, expression.as_ref());
            }
        }
        builder.build()
    }
}
