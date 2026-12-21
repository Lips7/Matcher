#![cfg_attr(
    all(target_arch = "aarch64", not(target_vendor = "apple")),
    feature(stdarch_aarch64_sve)
)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]

//! Compile textual rules once and query UTF-8 inputs repeatedly.
//!
//! `SimpleMatcher` owns immutable indexes and can be shared across threads.
//! Each query chooses how much evidence it needs: existence, the complete set
//! of matching rules, or the earliest proof in the original input.

mod batch;
mod compiler;
mod query;
mod search;
mod syntax;
mod views;

use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::HashMap,
    sync::Arc,
};

use compiler::{Compiled, RuleSpec};
use query::{LiteralBits, Scratch};
pub use syntax::RuleError;
pub use views::ProcessType;

/// Borrowed input rules grouped by transformation and identifier.
pub type SimpleTable<'a> = HashMap<ProcessType, HashMap<u32, &'a str>>;
/// Owned or borrowed input rules, suitable for deserialization.
pub type SimpleTableSerde<'a> = HashMap<ProcessType, HashMap<u32, Cow<'a, str>>>;
/// A satisfied rule, borrowing its original expression from the matcher.
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SimpleResult<'a> {
    /// Caller assigned identifier.
    pub word_id: u32,
    /// Original rule expression.
    pub word: Cow<'a, str>,
}
/// A proof and its half-open byte range in the original input.
#[derive(Debug, PartialEq, Eq)]
pub struct PositionedMatch<'a> {
    /// Matched rule.
    pub result: SimpleResult<'a>,
    /// Start byte offset.
    pub start: usize,
    /// End byte offset.
    pub end: usize,
}
/// Matcher construction failure.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum MatcherError {
    /// Search index construction failed.
    AutomatonBuild { reason: String },
    /// Invalid process type bits.
    InvalidProcessType { bits: u8 },
    /// No rules were supplied.
    EmptyPatterns,
    /// A rule could not be parsed.
    InvalidRule { id: u32, reason: RuleError },
}
impl std::fmt::Display for MatcherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AutomatonBuild { reason } => write!(f, "automaton build failed: {reason}"),
            Self::InvalidProcessType { bits } => write!(f, "invalid ProcessType bits: {bits:#04x}"),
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
pub struct SimpleMatcherBuilder<'a> {
    rules: Vec<RuleSpec<'a>>,
}

impl Default for SimpleMatcherBuilder<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> SimpleMatcherBuilder<'a> {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Adds or replaces a rule with the same process type and identifier.
    #[must_use]
    pub fn add_word(
        mut self,
        process_type: ProcessType,
        word_id: u32,
        word: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push(RuleSpec {
            process_type,
            id: word_id,
            expression: word.into(),
        });
        self
    }

    pub fn build(self) -> Result<SimpleMatcher, MatcherError> {
        Ok(SimpleMatcher {
            compiled: Arc::new(Compiled::build(self.rules)?),
        })
    }
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::new());
    static LITERAL_BITS: RefCell<LiteralBits> = RefCell::new(LiteralBits::default());
    static IN_CALLBACK: Cell<bool> = const { Cell::new(false) };
}

fn check_reentrant() {
    IN_CALLBACK.with(|active| assert!(!active.get(), "reentrant matcher scan"));
}

struct CallbackGuard;

impl CallbackGuard {
    fn enter() -> Self {
        check_reentrant();
        IN_CALLBACK.with(|active| active.set(true));
        Self
    }
}

impl Drop for CallbackGuard {
    fn drop(&mut self) {
        IN_CALLBACK.with(|active| active.set(false));
    }
}

/// Immutable matching plans for a set of text rules.
#[derive(Clone)]
pub struct SimpleMatcher {
    compiled: Arc<Compiled>,
}

impl std::fmt::Debug for SimpleMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimpleMatcher")
            .field("rule_count", &self.compiled.rule_count())
            .finish_non_exhaustive()
    }
}
impl SimpleMatcher {
    /// Creates a builder.
    pub fn builder<'a>() -> SimpleMatcherBuilder<'a> {
        SimpleMatcherBuilder::new()
    }

    /// Builds a matcher from a borrowed or owned rule table.
    pub fn new<'a, I, S1, S2>(
        table: &'a HashMap<ProcessType, HashMap<u32, I, S1>, S2>,
    ) -> Result<Self, MatcherError>
    where
        I: AsRef<str> + 'a,
    {
        let mut builder = SimpleMatcherBuilder::new();
        for (&process_type, bucket) in table {
            if process_type.is_empty() || ProcessType::from_bits(process_type.bits()).is_none() {
                return Err(MatcherError::InvalidProcessType {
                    bits: process_type.bits(),
                });
            }
            for (&word_id, word) in bucket {
                builder = builder.add_word(process_type, word_id, word.as_ref());
            }
        }
        builder.build()
    }

    /// Estimates matcher owned heap storage, excluding thread local scratch.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.compiled.heap_bytes()
    }

    /// Checks whether at least one rule is satisfied.
    ///
    /// ```
    /// use matcher_rs::{ProcessType, SimpleMatcher};
    ///
    /// let matcher = SimpleMatcher::builder()
    ///     .add_word(ProcessType::NONE, 8, "cat|dog&food~spoiled")
    ///     .build()?;
    /// assert!(matcher.is_match("dog food"));
    /// assert!(!matcher.is_match("dog food is spoiled"));
    /// # Ok::<(), matcher_rs::MatcherError>(())
    /// ```
    pub fn is_match(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        check_reentrant();
        if let Some(found) = self.compiled.literal_exists(text) {
            return found;
        }
        self.find_any(text).is_some()
    }

    /// Returns an arbitrary satisfied rule.
    pub fn find_match(&self, text: &str) -> Option<SimpleResult<'_>> {
        if text.is_empty() {
            return None;
        }
        check_reentrant();
        self.find_any(text)
    }

    fn find_any(&self, text: &str) -> Option<SimpleResult<'_>> {
        if self.compiled.literal_queries() {
            return self.compiled.any_literal(text);
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.any(text, scratch))
    }

    /// Returns each satisfied rule once. The result order is unspecified.
    pub fn process(&self, text: &str) -> Vec<SimpleResult<'_>> {
        let mut results = Vec::new();
        self.process_into(text, &mut results);
        results
    }

    /// Appends satisfied rules to the caller's reusable output buffer.
    pub fn process_into<'a>(&'a self, text: &str, output: &mut Vec<SimpleResult<'a>>) {
        if text.is_empty() {
            return;
        }
        check_reentrant();
        if self.compiled.literal_queries() {
            LITERAL_BITS.with_borrow_mut(|bits| self.compiled.all_literals(text, bits, output));
            return;
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.all(text, scratch, output));
    }

    /// Returns the proof with the earliest original byte offset. Equal starts
    /// are ordered by end offset, canonical process type, then rule ID.
    pub fn find_first_match(&self, text: &str) -> Option<PositionedMatch<'_>> {
        if text.is_empty() {
            return None;
        }
        check_reentrant();
        if self.compiled.literal_queries() {
            return self.compiled.first_literal(text);
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.first(text, scratch))
    }

    /// Visits matching rules in unspecified order until the callback returns
    /// true. Returns whether the callback stopped delivery. General rules may
    /// require a full scan before delivery. Do not run a nonempty matcher query
    /// on the same thread from this callback.
    pub fn for_each_match<'a>(
        &'a self,
        text: &'a str,
        on_match: impl FnMut(SimpleResult<'a>) -> bool,
    ) -> bool {
        if text.is_empty() {
            return false;
        }
        let _guard = CallbackGuard::enter();
        if self.compiled.literal_queries() {
            return LITERAL_BITS
                .with_borrow_mut(|bits| self.compiled.for_each_literal(text, bits, on_match));
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.for_each_match(text, scratch, on_match))
    }

    fn batch_is_match_into(&self, texts: &[&str], output: &mut [bool]) {
        if !batch::exists(texts, &self.compiled, output) {
            batch::map(texts, output, |text| self.is_match(text));
        }
    }

    fn batch_find_match_into<'a>(
        &'a self,
        texts: &[&str],
        output: &mut [Option<SimpleResult<'a>>],
    ) {
        if !batch::find(texts, &self.compiled, output) {
            batch::map(texts, output, |text| self.find_match(text));
        }
    }

    fn fill_batch_results<'a>(&'a self, texts: &[&str], output: &mut [Vec<SimpleResult<'a>>]) {
        if !batch::process(texts, &self.compiled, output, |text| self.process(text)) {
            batch::map(texts, output, |text| self.process(text));
        }
    }

    /// Runs existence queries in input order on the calling thread.
    pub fn batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        batch::run(texts, |docs, out| self.batch_is_match_into(docs, out))
    }
    /// Runs exhaustive queries in input order.
    pub fn batch_process<'a>(&'a self, texts: &[&'a str]) -> Vec<Vec<SimpleResult<'a>>> {
        batch::run(texts, |docs, out| self.fill_batch_results(docs, out))
    }
    /// Replaces both buffers with all matches in input order on the calling
    /// thread. Row `i` occupies `results[offsets[i]..offsets[i + 1]]`. Empty
    /// input leaves a single zero offset. Match order within a row is
    /// unspecified.
    ///
    /// ```
    /// use matcher_rs::{ProcessType, SimpleMatcher};
    /// let matcher = SimpleMatcher::builder()
    ///     .add_word(ProcessType::NONE, 7, "猫")
    ///     .build()?;
    /// let (mut results, mut offsets) = (Vec::new(), Vec::new());
    /// matcher.batch_process_into(&["猫", "", "小猫"], &mut results, &mut offsets);
    /// assert_eq!(offsets, [0, 1, 1, 2]);
    /// assert_eq!(results[0].word_id, 7);
    /// # Ok::<(), matcher_rs::MatcherError>(())
    /// ```
    pub fn batch_process_into<'a>(
        &'a self,
        texts: &[&str],
        results: &mut Vec<SimpleResult<'a>>,
        offsets: &mut Vec<usize>,
    ) {
        batch::check(texts);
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
                self.process_into(text, results);
                offsets.push(results.len());
            }
        }
    }

    /// Finds an arbitrary match for each input.
    pub fn batch_find_match<'a>(&'a self, texts: &[&'a str]) -> Vec<Option<SimpleResult<'a>>> {
        batch::run(texts, |docs, out| self.batch_find_match_into(docs, out))
    }
    /// Runs earliest-position queries in input order.
    pub fn batch_find_first_match(&self, texts: &[&str]) -> Vec<Option<PositionedMatch<'_>>> {
        batch::run(texts, |docs, out| {
            batch::map(docs, out, |text| self.find_first_match(text))
        })
    }

    /// Runs ordered existence queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        batch::par_run(texts, |docs, out| self.batch_is_match_into(docs, out))
    }

    /// Runs ordered exhaustive queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_process<'a>(&'a self, texts: &[&'a str]) -> Vec<Vec<SimpleResult<'a>>> {
        batch::par_run(texts, |docs, out| self.fill_batch_results(docs, out))
    }

    /// Finds an arbitrary match per input using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_find_match<'a>(&'a self, texts: &[&'a str]) -> Vec<Option<SimpleResult<'a>>> {
        batch::par_run(texts, |docs, out| self.batch_find_match_into(docs, out))
    }

    /// Runs earliest-position queries using the current Rayon pool.
    #[cfg(feature = "parallel")]
    pub fn par_batch_find_first_match(&self, texts: &[&str]) -> Vec<Option<PositionedMatch<'_>>> {
        batch::par_run(texts, |docs, out| {
            batch::map(docs, out, |text| self.find_first_match(text))
        })
    }
}
