#![cfg_attr(
    all(target_arch = "aarch64", not(target_vendor = "apple")),
    feature(stdarch_aarch64_sve)
)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]

//! Compile textual rules once and query UTF-8 inputs repeatedly.
//!
//! `Matcher` owns immutable indexes and can be shared across threads.
//! Each query chooses how much evidence it needs: existence, the complete set
//! of matching rules, or the earliest proof in the original input.

mod batch;
mod compiler;
mod query;
mod search;
mod syntax;
mod table;
mod views;

use std::{borrow::Cow, cell::RefCell, collections::HashMap, sync::Arc};

use compiler::{Compiled, RuleSpec};
use query::{LiteralBits, Scratch};
pub use syntax::RuleError;
pub use table::RuleTableSerde;
pub use views::Transform;

/// Borrowed input rules grouped by transformation and identifier.
pub type RuleTable<'a> = HashMap<Transform, HashMap<RuleId, &'a str>>;

/// Unique within one compiled matcher. All values, including zero, are valid.
pub type RuleId = u32;

/// Original metadata for a rule, borrowed from its matcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Rule<'a> {
    pub id: RuleId,
    pub transform: Transform,
    pub expression: &'a str,
}

/// One rule's earliest proof in the original input. The half-open byte range
/// covers its required positive evidence, including gaps between terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Match {
    pub id: RuleId,
    /// Inclusive UTF-8 byte offset in the original text.
    pub start: usize,
    /// Exclusive UTF-8 byte offset in the original text.
    pub end: usize,
}

impl Match {
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}

/// Matcher construction failure.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum MatcherError {
    /// Search index construction failed.
    AutomatonBuild { reason: String },
    /// Invalid process type bits.
    InvalidTransform { bits: u8 },
    /// The same ID was registered more than once, even across transforms.
    DuplicateId { id: RuleId },
    /// No rules were supplied.
    EmptyPatterns,
    /// A rule could not be parsed.
    InvalidRule { id: u32, reason: RuleError },
}
impl std::fmt::Display for MatcherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AutomatonBuild { reason } => write!(f, "automaton build failed: {reason}"),
            Self::InvalidTransform { bits } => write!(f, "invalid Transform bits: {bits:#04x}"),
            Self::DuplicateId { id } => write!(f, "duplicate rule ID {id}"),
            Self::EmptyPatterns => {
                f.write_str("empty pattern set: at least one scannable pattern is required")
            }
            Self::InvalidRule { id, reason } => write!(f, "rule {id}: {reason}"),
        }
    }
}
impl std::error::Error for MatcherError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidRule { reason, .. } => Some(reason),
            _ => None,
        }
    }
}
/// Collects rules before compiling an immutable matcher.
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

    /// Registers a rule. Duplicate IDs fail at build time.
    #[must_use]
    pub fn add_rule(
        mut self,
        id: RuleId,
        transform: Transform,
        expression: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            process_type: transform,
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

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
    static LITERAL_BITS: RefCell<LiteralBits> = RefCell::new(LiteralBits::default());
}

/// Immutable matching plans for a set of text rules.
#[derive(Clone)]
pub struct Matcher {
    compiled: Arc<Compiled>,
}

impl std::fmt::Debug for Matcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Matcher")
            .field("rule_count", &self.compiled.rule_count())
            .finish_non_exhaustive()
    }
}
impl Matcher {
    /// Creates a builder.
    pub fn builder<'a>() -> MatcherBuilder<'a> {
        MatcherBuilder::new()
    }

    /// Builds a matcher from a borrowed or owned rule table.
    pub fn new<'a, I, S1, S2>(
        table: &'a HashMap<Transform, HashMap<RuleId, I, S1>, S2>,
    ) -> Result<Self, MatcherError>
    where
        I: AsRef<str> + 'a,
    {
        let mut builder = MatcherBuilder::new();
        for (&process_type, bucket) in table {
            if process_type.is_empty() || Transform::from_bits(process_type.bits()).is_none() {
                return Err(MatcherError::InvalidTransform {
                    bits: process_type.bits(),
                });
            }
            for (&word_id, word) in bucket {
                builder = builder.add_rule(word_id, process_type, word.as_ref());
            }
        }
        builder.build()
    }

    /// Looks up the original expression and canonical transformation flags.
    pub fn rule(&self, id: RuleId) -> Option<Rule<'_>> {
        self.compiled.rule(id)
    }

    /// Estimates matcher owned heap storage, excluding thread local scratch.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.compiled.heap_bytes()
    }

    /// Checks whether at least one rule is satisfied.
    ///
    /// ```
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_rule(8, Transform::NONE, "cat|dog&food~spoiled")
    ///     .build()?;
    /// assert!(matcher.is_match("dog food"));
    /// assert!(!matcher.is_match("dog food is spoiled"));
    /// # Ok::<(), matcher_rs::MatcherError>(())
    /// ```
    pub fn is_match(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if let Some(found) = self.compiled.literal_exists(text) {
            return found;
        }
        self.any_nonempty(text).is_some()
    }

    /// Returns an arbitrary satisfied rule.
    pub fn find_any(&self, text: &str) -> Option<RuleId> {
        if text.is_empty() {
            return None;
        }
        self.any_nonempty(text)
    }

    fn any_nonempty(&self, text: &str) -> Option<RuleId> {
        if self.compiled.literal_queries() {
            return self.compiled.any_literal(text);
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.any(text, scratch))
    }

    /// Returns each satisfied rule once. The result order is unspecified.
    pub fn match_ids(&self, text: &str) -> Vec<RuleId> {
        let mut results = Vec::new();
        self.match_ids_into(text, &mut results);
        results
    }

    /// Appends satisfied rules to the caller's reusable output buffer.
    pub fn match_ids_into(&self, text: &str, output: &mut Vec<RuleId>) {
        if text.is_empty() {
            return;
        }
        if self.compiled.literal_queries() {
            LITERAL_BITS.with_borrow_mut(|bits| self.compiled.all_literals(text, bits, output));
            return;
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.all(text, scratch, output));
    }

    /// Returns the proof with the earliest original byte offset. Equal starts
    /// are ordered by end offset, canonical transform bits, then rule ID.
    pub fn find(&self, text: &str) -> Option<Match> {
        if text.is_empty() {
            return None;
        }
        if self.compiled.literal_queries() {
            return self.compiled.first_literal(text);
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.first(text, scratch))
    }

    /// One earliest proof per matching rule, in unspecified order.
    pub fn find_all(&self, text: &str) -> Vec<Match> {
        let mut output = Vec::new();
        self.find_all_into(text, &mut output);
        output
    }

    /// Appends one earliest proof per matching rule to a reusable buffer.
    pub fn find_all_into(&self, text: &str, output: &mut Vec<Match>) {
        if text.is_empty() {
            return;
        }
        if let Some(rules) = self.compiled.plain_rules() {
            LITERAL_BITS.with_borrow_mut(|bits| {
                self.compiled.plain_positions(text, rules, bits, output);
            });
        } else {
            SCRATCH.with_borrow_mut(|scratch| self.compiled.all_positions(text, scratch, output));
        }
    }

    fn batch_is_match_into(&self, texts: &[&str], output: &mut [bool]) {
        if !batch::exists(texts, &self.compiled, output) {
            batch::map(texts, output, |text| self.is_match(text));
        }
    }

    fn batch_find_any_into(&self, texts: &[&str], output: &mut [Option<RuleId>]) {
        if !batch::find(texts, &self.compiled, output) {
            batch::map(texts, output, |text| self.find_any(text));
        }
    }

    fn fill_batch_results(&self, texts: &[&str], output: &mut [Vec<RuleId>]) {
        if !batch::process(texts, &self.compiled, output, |text| self.match_ids(text)) {
            batch::map(texts, output, |text| self.match_ids(text));
        }
    }

    /// Runs existence queries in input order on the calling thread.
    pub fn batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        batch::run(texts, |docs, out| self.batch_is_match_into(docs, out))
    }
    /// Runs exhaustive queries in input order.
    pub fn batch_match_ids(&self, texts: &[&str]) -> Vec<Vec<RuleId>> {
        batch::run(texts, |docs, out| self.fill_batch_results(docs, out))
    }
    /// Replaces both buffers with all matches in input order on the calling
    /// thread. Row `i` occupies `results[offsets[i]..offsets[i + 1]]`. Empty
    /// input leaves a single zero offset. Match order within a row is
    /// unspecified.
    ///
    /// ```
    /// use matcher_rs::{Matcher, Transform};
    /// let matcher = Matcher::builder()
    ///     .add_rule(7, Transform::NONE, "猫")
    ///     .build()?;
    /// let (mut results, mut offsets) = (Vec::new(), Vec::new());
    /// matcher.batch_match_ids_into(&["猫", "", "小猫"], &mut results, &mut offsets);
    /// assert_eq!(offsets, [0, 1, 1, 2]);
    /// assert_eq!(results[0], 7);
    /// # Ok::<(), matcher_rs::MatcherError>(())
    /// ```
    pub fn batch_match_ids_into(
        &self,
        texts: &[&str],
        results: &mut Vec<RuleId>,
        offsets: &mut Vec<usize>,
    ) {
        results.clear();
        offsets.clear();
        offsets.reserve(texts.len() + 1);
        offsets.push(0);
        if batch::exhaustive(texts, &self.compiled).is_some() {
            // DFA lanes finish out of order. Drain bounded windows in row
            // order.
            let mut slots: [Vec<_>; 64] = std::array::from_fn(|_| Vec::new());
            for chunk in texts.chunks(slots.len()) {
                let rows = &mut slots[..chunk.len()];
                self.fill_batch_results(chunk, rows);
                for row in rows {
                    results.append(row);
                    offsets.push(results.len());
                }
            }
        } else {
            for text in texts {
                self.match_ids_into(text, results);
                offsets.push(results.len());
            }
        }
    }

    /// Finds an arbitrary match for each input.
    pub fn batch_find_any(&self, texts: &[&str]) -> Vec<Option<RuleId>> {
        batch::run(texts, |docs, out| self.batch_find_any_into(docs, out))
    }
    /// Runs earliest-position queries in input order.
    pub fn batch_find(&self, texts: &[&str]) -> Vec<Option<Match>> {
        texts.iter().map(|text| self.find(text)).collect()
    }

    /// Runs ordered existence queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        batch::par_run(texts, |docs, out| self.batch_is_match_into(docs, out))
    }

    /// Runs ordered exhaustive queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_match_ids(&self, texts: &[&str]) -> Vec<Vec<RuleId>> {
        batch::par_run(texts, |docs, out| self.fill_batch_results(docs, out))
    }

    /// Finds an arbitrary match per input using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_find_any(&self, texts: &[&str]) -> Vec<Option<RuleId>> {
        batch::par_run(texts, |docs, out| self.batch_find_any_into(docs, out))
    }

    /// Runs earliest-position queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_find(&self, texts: &[&str]) -> Vec<Option<Match>> {
        batch::par_run(texts, |docs, out| {
            batch::map(docs, out, |text| self.find(text))
        })
    }

    /// Returns one row per input, preserving input order.
    pub fn batch_find_all(&self, texts: &[&str]) -> Vec<Vec<Match>> {
        texts.iter().map(|text| self.find_all(text)).collect()
    }

    /// Replaces both buffers. Row i occupies results[offsets[i]..offsets[i+1]].
    pub fn batch_find_all_into(
        &self,
        texts: &[&str],
        results: &mut Vec<Match>,
        offsets: &mut Vec<usize>,
    ) {
        results.clear();
        offsets.clear();
        offsets.reserve(texts.len() + 1);
        offsets.push(0);
        for text in texts {
            self.find_all_into(text, results);
            offsets.push(results.len());
        }
    }

    /// Runs ordered positional queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_find_all(&self, texts: &[&str]) -> Vec<Vec<Match>> {
        batch::par_run(texts, |docs, out| {
            batch::map(docs, out, |text| self.find_all(text))
        })
    }
}
