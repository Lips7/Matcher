//! Compile textual rules once and query UTF-8 inputs repeatedly.
//!
//! `SimpleMatcher` owns immutable indexes and can be shared across threads.
//! Each query chooses how much evidence it needs: existence, the complete set
//! of matching rules, or the earliest proof in the original input.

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

use compiler::{CompileOptions, Compiled, PositionPlan, RuleSpec};
#[cfg(feature = "_bench")]
use query::Sparse;
use query::{Dense, LiteralBits, Scratch};
#[cfg(feature = "_bench")]
#[doc(hidden)]
pub use search::SearchBackend;
pub use syntax::RuleError;
pub use views::{ProcessType, reduce_text_process, reduce_text_process_emit, text_process};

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
#[cfg(feature = "_bench")]
#[derive(Clone, Copy, Default)]
enum ScratchLayout {
    #[default]
    Dense,
    Sparse,
    Adaptive,
}

/// Collects rules before compiling an immutable matcher.
pub struct SimpleMatcherBuilder<'a> {
    rules: Vec<(ProcessType, u32, Cow<'a, str>)>,
    options: CompileOptions,
    #[cfg(feature = "_bench")]
    scratch_layout: ScratchLayout,
}

impl Default for SimpleMatcherBuilder<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> SimpleMatcherBuilder<'a> {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            options: CompileOptions {
                literal_queries: true,
                position_plan: PositionPlan::Resume,
                production_routes: true,
                ..CompileOptions::default()
            },
            #[cfg(feature = "_bench")]
            scratch_layout: ScratchLayout::Dense,
        }
    }

    /// Use the historical general evaluator for controlled comparisons.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_fixed_plan(mut self) -> Self {
        self.options.literal_queries = false;
        self.options.position_plan = PositionPlan::General;
        self.options.literal_proofs = compiler::LiteralProofs::Fixed;
        self.options.production_routes = false;
        self
    }

    /// Adds or replaces a rule with the same process type and identifier.
    #[must_use]
    pub fn add_word(
        mut self,
        process_type: ProcessType,
        word_id: u32,
        word: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.rules.push((process_type, word_id, word.into()));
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

    /// Force scratch allocation only for visited slots.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_sparse_state(mut self) -> Self {
        self.scratch_layout = ScratchLayout::Sparse;
        self
    }

    /// Use sparse slots for short queries over large, low-fanout dictionaries.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_adaptive_state(mut self) -> Self {
        self.scratch_layout = ScratchLayout::Adaptive;
        self
    }

    /// Compile direct literal plans when all rules require one unguarded hit.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_compiled_literal_queries(mut self) -> Self {
        self.options.literal_queries = true;
        self.options.production_routes = false;
        self
    }

    /// Probe a bounded transformed prefix for early positional proofs.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_position_prefix(mut self) -> Self {
        self.options.literal_queries = true;
        self.options.position_plan = PositionPlan::Prefix;
        self.options.production_routes = false;
        self.options.literal_proofs = compiler::LiteralProofs::Adaptive;
        self
    }

    /// Use one full projected view and one literal finder for positional
    /// benchmark comparisons.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_position_single(mut self) -> Self {
        self.options.literal_queries = true;
        self.options.position_plan = PositionPlan::Full;
        self.options.production_routes = false;
        self.options.literal_proofs = compiler::LiteralProofs::Adaptive;
        self
    }

    /// Resume a bounded positional projection after a miss in benchmark
    /// comparisons.
    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn with_position_resume(mut self) -> Self {
        self.options.literal_queries = true;
        self.options.position_plan = PositionPlan::Resume;
        self.options.production_routes = false;
        self.options.literal_proofs = compiler::LiteralProofs::Adaptive;
        self
    }

    pub fn build(self) -> Result<SimpleMatcher, MatcherError> {
        let rules = self
            .rules
            .into_iter()
            .map(|(process_type, id, word)| RuleSpec {
                process_type,
                id,
                expression: word.into_owned(),
            })
            .collect();
        Ok(SimpleMatcher {
            compiled: Arc::new(Compiled::build(rules, self.options)?),
            #[cfg(feature = "_bench")]
            scratch_layout: self.scratch_layout,
        })
    }
}

thread_local! {
    static SCRATCH: RefCell<Scratch<Dense>> = RefCell::new(Scratch::new());
    #[cfg(feature = "_bench")]
    static SPARSE_SCRATCH: RefCell<Scratch<Sparse>> = RefCell::new(Scratch::new());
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
    #[cfg(feature = "_bench")]
    scratch_layout: ScratchLayout,
}

impl std::fmt::Debug for SimpleMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimpleMatcher")
            .field("rule_count", &self.compiled.rules.len())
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

    #[cfg(feature = "_bench")]
    #[doc(hidden)]
    pub fn index_heap_bytes(&self) -> usize {
        self.compiled.index_heap_bytes()
    }

    #[cfg(feature = "_bench")]
    fn use_sparse(&self, text: &str) -> bool {
        match self.scratch_layout {
            ScratchLayout::Dense => false,
            ScratchLayout::Sparse => true,
            ScratchLayout::Adaptive => {
                let rules = self.compiled.rules.len();
                rules >= 8_192
                    && text.len() <= (rules / 2).min(16_384)
                    && !self.compiled.has_shared_facts
            }
        }
    }

    #[cfg(feature = "_bench")]
    fn with_sparse<R>(&self, query: impl FnOnce(&mut Scratch<Sparse>) -> R) -> R {
        if matches!(self.scratch_layout, ScratchLayout::Adaptive) {
            SCRATCH.with_borrow_mut(Scratch::discard_large);
        }
        SPARSE_SCRATCH.with_borrow_mut(query)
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
    pub fn find_match<'a>(&'a self, text: &'a str) -> Option<SimpleResult<'a>> {
        if text.is_empty() {
            return None;
        }
        check_reentrant();
        self.find_any(text)
    }

    fn find_any(&self, text: &str) -> Option<SimpleResult<'_>> {
        if self.compiled.uses_literal_queries(text) {
            return self.compiled.any_literal(text);
        }
        #[cfg(feature = "_bench")]
        if self.use_sparse(text) {
            return self.with_sparse(|scratch| self.compiled.any(text, scratch));
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.any(text, scratch))
    }

    /// Returns each satisfied rule once. The result order is unspecified.
    pub fn process<'a>(&'a self, text: &'a str) -> Vec<SimpleResult<'a>> {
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
        if self.compiled.uses_literal_queries(text) {
            LITERAL_BITS.with_borrow_mut(|bits| self.compiled.all_literals(text, bits, output));
            return;
        }
        #[cfg(feature = "_bench")]
        if self.use_sparse(text) {
            self.with_sparse(|scratch| self.compiled.all(text, scratch, output));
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
        if self.compiled.uses_literal_queries(text) {
            return self.compiled.first_literal(text);
        }
        #[cfg(feature = "_bench")]
        if self.use_sparse(text) {
            return self.with_sparse(|scratch| self.compiled.first(text, scratch));
        }
        SCRATCH.with_borrow_mut(|scratch| self.compiled.first(text, scratch))
    }

    /// Calls the callback for each matching rule until it returns true.
    pub fn for_each_match<'a>(
        &'a self,
        text: &'a str,
        on_match: impl FnMut(SimpleResult<'a>) -> bool,
    ) -> bool {
        if text.is_empty() {
            return false;
        }
        let _guard = CallbackGuard::enter();
        SCRATCH.with_borrow_mut(|scratch| self.compiled.for_each_match(text, scratch, on_match))
    }

    /// Runs existence queries in input order.
    pub fn batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        batch(texts, |text| self.is_match(text))
    }
    /// Runs exhaustive queries in input order.
    pub fn batch_process<'a>(&'a self, texts: &[&'a str]) -> Vec<Vec<SimpleResult<'a>>> {
        batch(texts, |text| self.process(text))
    }
    /// Finds an arbitrary match for each input.
    pub fn batch_find_match<'a>(&'a self, texts: &[&'a str]) -> Vec<Option<SimpleResult<'a>>> {
        batch(texts, |text| self.find_match(text))
    }
    /// Runs earliest-position queries in input order.
    pub fn batch_find_first_match(&self, texts: &[&str]) -> Vec<Option<PositionedMatch<'_>>> {
        batch(texts, |text| self.find_first_match(text))
    }
}

#[cfg(feature = "rayon")]
fn batch<'a, T: Send, F: Fn(&'a str) -> T + Sync + Send>(texts: &[&'a str], f: F) -> Vec<T> {
    use rayon::prelude::*;
    texts.par_iter().map(|text| f(text)).collect()
}

#[cfg(not(feature = "rayon"))]
fn batch<'a, T, F: Fn(&'a str) -> T>(texts: &[&'a str], f: F) -> Vec<T> {
    texts.iter().map(|text| f(text)).collect()
}
