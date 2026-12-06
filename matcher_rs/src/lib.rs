//! Compile textual rules once and query UTF-8 inputs repeatedly.
//!
//! `Matcher` owns immutable indexes and can be shared across threads. Each
//! query chooses how much evidence it needs: existence, the complete set of
//! matching rules, or the earliest proof in the original input.

mod compiler;
mod query;
mod search;
mod syntax;
mod views;

use std::{cell::RefCell, ops::Range};

use compiler::{CompileOptions, Compiled, RuleSpec};
use query::Scratch;
#[cfg(feature = "_bench")]
#[doc(hidden)]
pub use search::SearchBackend;
pub use syntax::{BuildError, RuleError};
pub use views::ProcessType;

/// The caller's identity and original expression for one satisfied rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleMatch<'a> {
    pub id: u32,
    pub expression: &'a str,
    pub process_type: ProcessType,
}

/// A rule and the half-open UTF-8 byte range of its proof in the original text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionedMatch<'a> {
    pub rule: RuleMatch<'a>,
    pub range: Range<usize>,
}

/// Collects rules before compiling an immutable matcher.
#[derive(Default)]
pub struct MatcherBuilder {
    rules: Vec<RuleSpec>,
    options: CompileOptions,
}

impl MatcherBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a rule. The most recent registration for a canonical process
    /// type and ID wins.
    pub fn rule(
        mut self,
        process_type: ProcessType,
        id: u32,
        expression: impl Into<String>,
    ) -> Self {
        self.rules.push(RuleSpec {
            process_type,
            id,
            expression: expression.into(),
        });
        self
    }

    /// Use unabbreviated hit dispatch for controlled benchmark comparisons.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_direct_evidence(mut self) -> Self {
        self.options.direct_evidence = true;
        self
    }

    /// Select a backend for controlled comparisons.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_search_backend(mut self, backend: SearchBackend) -> Self {
        self.options.backend = backend;
        self
    }

    /// Use one index shared across view groups for controlled comparisons.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_shared_index(mut self) -> Self {
        self.options.shared_index = true;
        self
    }

    /// Share an exact index when groups use the same ordered literals and
    /// probe.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_interned_indexes(mut self) -> Self {
        self.options.intern_indexes = true;
        self
    }

    /// Let a complete one-literal group use an existence proof for all its
    /// rules.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_literal_proofs(mut self) -> Self {
        self.options.literal_proofs = compiler::LiteralProofs::Always;
        self
    }

    /// Use a direct proof only for the measured input and rule shapes.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_adaptive_literal_proofs(mut self) -> Self {
        self.options.literal_proofs = compiler::LiteralProofs::Adaptive;
        self
    }

    pub fn build(self) -> Result<Matcher, BuildError> {
        Ok(Matcher {
            compiled: Compiled::build(self.rules, self.options)?,
        })
    }
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
}

/// Immutable matching plans for a set of text rules.
pub struct Matcher {
    compiled: Compiled,
}

impl Matcher {
    pub fn builder() -> MatcherBuilder {
        MatcherBuilder::new()
    }

    /// Heap storage reported by the search indexes, excluding query state.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn index_heap_bytes(&self) -> usize {
        self.compiled.index_heap_bytes()
    }

    /// Checks whether at least one rule is satisfied.
    ///
    /// ```
    /// use matcher_rs::{Matcher, ProcessType};
    ///
    /// let matcher = Matcher::builder()
    ///     .rule(ProcessType::NONE, 8, "cat|dog&food~spoiled")
    ///     .build()?;
    /// assert!(matcher.is_match("dog food"));
    /// assert!(!matcher.is_match("dog food is spoiled"));
    /// # Ok::<(), matcher_rs::BuildError>(())
    /// ```
    pub fn is_match(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if let Some(found) = self.compiled.literal_exists(text) {
            return found;
        }
        self.find_match(text).is_some()
    }

    /// Returns an arbitrary satisfied rule.
    pub fn find_match(&self, text: &str) -> Option<RuleMatch<'_>> {
        if text.is_empty() {
            return None;
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.any(text, scratch))
    }

    /// Returns each satisfied rule once. The result order is unspecified.
    pub fn process(&self, text: &str) -> Vec<RuleMatch<'_>> {
        let mut results = Vec::new();
        self.process_into(text, &mut results);
        results
    }

    /// Appends satisfied rules to the caller's reusable output buffer.
    pub fn process_into<'a>(&'a self, text: &str, output: &mut Vec<RuleMatch<'a>>) {
        if !text.is_empty() {
            SCRATCH.with_borrow_mut(|scratch| self.compiled.all(text, scratch, output));
        }
    }

    /// Returns the proof with the earliest original byte offset. Equal starts
    /// are ordered by end offset, canonical process type, then rule ID.
    pub fn find_first_match(&self, text: &str) -> Option<PositionedMatch<'_>> {
        if text.is_empty() {
            return None;
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.first(text, scratch))
    }

    /// Runs existence queries in input order.
    pub fn batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        texts.iter().map(|text| self.is_match(text)).collect()
    }

    /// Runs exhaustive queries in input order.
    pub fn batch_process(&self, texts: &[&str]) -> Vec<Vec<RuleMatch<'_>>> {
        texts.iter().map(|text| self.process(text)).collect()
    }

    /// Runs earliest-position queries in input order.
    pub fn batch_find_first_match(&self, texts: &[&str]) -> Vec<Option<PositionedMatch<'_>>> {
        texts
            .iter()
            .map(|text| self.find_first_match(text))
            .collect()
    }
}
