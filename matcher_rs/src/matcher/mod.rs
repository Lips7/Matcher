//! The public builder, compiled matcher and query entry points.
//!
//! # Public API Call Graph
//!
//! ```text
//! Matcher::builder() → add_literal / add_expression → build
//!   └─ Compiled::build → validate rules, group views and select indexes
//!
//! is_match / find_any         → existence or witness query
//! match_ids / match_ids_into  → collect satisfied rule IDs
//! find / find_all / find_all_into → resolve proofs to original byte spans
//! batch_*                     → serial queries or interleaved DFA scans
//! ```
//!
//! # Module Layout
//!
//! - `batch` preserves input order and manages flat output buffers.
//! - `table` implements the Serde wire format and native binding adapters.
//! - `compiler` owns the dictionary, rule metadata and execution plans.
//! - `query` evaluates conditions and projects matches onto the source.
//! - `search` supplies the indexes and scanning kernels.
//! - `syntax` parses expressions. `views` transforms rules and documents.
mod batch;
#[cfg(feature = "serde")]
pub(crate) mod table;

use std::{borrow::Cow, sync::Arc};

use crate::{
    Match, MatcherError, Rule, RuleId, RuleKind, Transform,
    compiler::{Compiled, RuleSpec},
};

/// Collects literal and expression rules for a single [`Matcher`].
///
/// Start with [`Matcher::builder`] or [`Self::new`]. Each call to
/// [`add_literal`](Self::add_literal) or [`add_expression`](Self::add_expression)
/// takes the builder by value and returns it with one more rule. Validation
/// and index construction happen together in [`build`](Self::build).
///
/// The lifetime `'a` covers borrowed rule text. You can mix borrowed `&str`
/// and owned [`String`] values. The compiled matcher owns its rules and can
/// outlive both the builder and the original strings.
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{MatcherBuilder, Transform};
///
/// let matcher = {
///     let label = String::from("AT&T");
///     MatcherBuilder::new()
///         .add_literal(1, Transform::NONE, label.as_str())
///         .add_expression(2, Transform::NORMALIZE, String::from("phone&plan"))
///         .build()
///         .unwrap()
/// };
///
/// assert_eq!(matcher.rule(1).unwrap().text, "AT&T");
/// assert_eq!(matcher.find_any("Phone plan"), Some(2));
/// ```
pub struct MatcherBuilder<'a> {
    pub(crate) rules: Vec<RuleSpec<'a>>,
}

impl Default for MatcherBuilder<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> MatcherBuilder<'a> {
    /// Creates an empty builder, equivalent to [`Matcher::builder`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{MatcherBuilder, MatcherError};
    ///
    /// let builder = MatcherBuilder::new();
    /// assert!(matches!(builder.build(), Err(MatcherError::EmptyPatterns)));
    /// ```
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Adds a rule whose text is parsed as an expression at [`build`](Self::build) time.
    ///
    /// The caller chooses the [`RuleId`] and the [`Transform`] used for matching.
    /// Use [`add_literal`](Self::add_literal) for text containing operator characters
    /// that should match themselves.
    ///
    /// | Expression | Requirement |
    /// | --- | --- |
    /// | `cat\|dog&food` | Either animal and the word fragment `food`, in either order |
    /// | `cat~dog` | `cat` present and `dog` absent throughout the input |
    /// | `aa{2}` | Exactly two occurrences of `aa`, including overlaps |
    /// | `a\|b{2,}` | At least two occurrences across the alternatives combined |
    /// | `x&y{0,2}` | A required `x` and at most two occurrences of `y` |
    /// | `\bcat\b` | `cat` bounded by the text edges or nonword characters |
    ///
    /// A bound applies to a whole segment. Repeating an identical condition
    /// does not increase its minimum. Counts use distinct intervals in a single
    /// transformed view. Positive segments can use different views, but a veto
    /// or an exceeded maximum in any eligible view rejects the whole rule.
    ///
    /// Bounds use decimal `u32` values. A finite maximum must be smaller than
    /// `u32::MAX`. Vetoes cannot carry count suffixes. At least one segment
    /// must require a hit. See [`RuleError`](crate::RuleError) for invalid
    /// combinations and [`build`](Self::build) for the rejection policy.
    ///
    /// Put `\b` at the beginning or end of an individual alternative. An edge
    /// fails only between two word characters (Unicode alphanumeric characters
    /// or `_`) in the searched view. For example, `\bcat\b` accepts `猫，cat。`
    /// and rejects `猫cat`. In Rust, a raw string keeps the backslash literal.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(1, Transform::NORMALIZE, r"\bcat\b|\bdog\b&food~spoiled")
    ///     .add_expression(2, Transform::NONE, "aa{2}")
    ///     .build()
    ///     .unwrap();
    ///
    /// assert_eq!(matcher.find_any("Food for DOG"), Some(1));
    /// assert!(!matcher.is_match("cat food, spoiled"));
    /// assert!(!matcher.is_match("catfish food"));
    /// assert_eq!(matcher.find_any("aaa"), Some(2));
    /// assert!(!matcher.is_match("aaaa"));
    /// ```
    ///
    /// A count must be met within one view. The following expression also
    /// requires the original hyphen, which survives in the companion view.
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(7, Transform::DELETE, "ab{2}&a-b")
    ///     .build()
    ///     .unwrap();
    ///
    /// assert!(matcher.is_match("ab a-b"));
    /// assert!(!matcher.is_match("a-b"));
    /// assert!(!matcher.is_match("ab a-b ab"));
    /// ```
    #[must_use]
    pub fn add_expression(
        self,
        id: RuleId,
        transform: Transform,
        expression: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.push(id, transform, RuleKind::Expression, expression.into())
    }

    /// Adds a rule that searches for the entire literal as a substring.
    ///
    /// Characters such as `&`, `|`, `~`, braces and `\b` have no special syntax.
    /// The selected [`Transform`] still applies. In particular, [`Transform::DELETE`]
    /// adds a view of the input with removable characters stripped while leaving
    /// the rule's punctuation intact. Use [`Transform::NONE`] for exact text.
    ///
    /// The original text and ID are available through [`Matcher::rule`] after
    /// [`build`](Self::build). IDs are shared with [`add_expression`](Self::add_expression).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NORMALIZE, "AT&T")
    ///     .add_literal(2, Transform::NONE, "a{2}")
    ///     .build()
    ///     .unwrap();
    ///
    /// assert_eq!(matcher.find_any("at&t"), Some(1));
    /// assert!(!matcher.is_match("T and AT"));
    /// assert_eq!(matcher.find_any("a{2}"), Some(2));
    /// assert!(!matcher.is_match("aa"));
    /// ```
    ///
    /// The transform argument must be a [`Transform`]. Use [`Transform::checked`]
    /// to validate a numeric mask from an external source.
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

    /// Consumes the builder and compiles the accepted rules into a [`Matcher`].
    ///
    /// The first valid rule for an ID wins across all transforms and both rule
    /// kinds. Invalid rules leave the ID available for a later entry. If rules
    /// are skipped, the compiler writes a summary and up to ten examples to
    /// standard error. Use [`Matcher::rule`] to inspect the accepted definition.
    ///
    /// # Errors
    ///
    /// Returns [`MatcherError::EmptyPatterns`] for an empty builder. If every
    /// rule is invalid, returns a validation error such as
    /// [`MatcherError::InvalidRule`] or [`MatcherError::InvalidTransform`].
    /// Index construction can fail with [`MatcherError::AutomatonBuild`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(7, Transform::NONE, "a{3,1}") // Invalid range.
    ///     .add_literal(7, Transform::NONE, "kept")
    ///     .add_literal(7, Transform::NORMALIZE, "duplicate")
    ///     .build()
    ///     .unwrap();
    ///
    /// assert_eq!(matcher.rule(7).unwrap().text, "kept");
    /// assert!(!matcher.is_match("duplicate"));
    /// ```
    pub fn build(self) -> Result<Matcher, MatcherError> {
        Ok(Matcher {
            compiled: Arc::new(Compiled::build(self.rules)?),
        })
    }
}

/// An immutable collection of compiled rules for searching UTF-8 text.
///
/// Construct a matcher with [`Matcher::builder`] and reuse it across documents.
/// Each query evaluates one complete document. Separate calls never share
/// matches, counts or vetoes.
///
/// # Pattern Syntax
///
/// [`MatcherBuilder::add_literal`] treats every character as text. Use
/// [`MatcherBuilder::add_expression`] to combine the following operators.
///
/// | Operator | Example | Meaning |
/// | --- | --- | --- |
/// | `\|` | `cat\|dog` | Either alternative satisfies the segment. |
/// | `&` | `cat&food` | Require both segments in any order. |
/// | `~` | `cat~dog` | Reject the document if `dog` occurs anywhere. |
/// | `{n}` | `cat{2}` | Exactly two occurrences. |
/// | `{n,}` | `cat{2,}` | At least two occurrences. |
/// | `{n,m}` | `cat{1,3}` | Between one and three occurrences, inclusive. |
/// | `\b` | `\bcat\b` | Guard both edges against adjacent word characters. |
///
/// Alternatives bind inside a segment. In `red|blue{2}&car~sold`, the
/// count applies to both colors together. The document must also contain
/// `car`. A later `sold` invalidates the result. Spaces are literal.
///
/// # How Matching Works
///
/// 1. **Compile the dictionary.** The builder validates definitions, merges
///    equivalent conditions and groups compatible rules. Multiple rules can
///    share a search pattern while keeping their own IDs and conditions.
/// 2. **Search the selected views.** Each rule sees the text produced by its
///    [`Transform`]. [`Transform::DELETE`] also keeps a companion view without
///    deletion. Different required segments can match in different views.
///    A single segment must reach its minimum within one view.
/// 3. **Resolve the result.** A veto or an exceeded maximum in any eligible
///    view rejects the rule. For position queries, the matcher maps the
///    required hits back to the source. A [`Match`] can include intervening
///    text, and a single source character can supply several transformed hits.
///
/// # Choosing a Query
///
/// | Evidence needed | One document | Several documents |
/// | --- | --- | --- |
/// | Any match | [`is_match`](Self::is_match) | [`batch_is_match`](Self::batch_is_match) |
/// | Any matching ID | [`find_any`](Self::find_any) | [`batch_find_any`](Self::batch_find_any) |
/// | All matching IDs | [`match_ids`](Self::match_ids) | [`batch_match_ids`](Self::batch_match_ids) |
/// | Earliest proof | [`find`](Self::find) | [`batch_find`](Self::batch_find) |
/// | One proof per rule | [`find_all`](Self::find_all) | [`batch_find_all`](Self::batch_find_all) |
///
/// ID-only queries avoid computing source ranges. For repeated searches,
/// [`match_ids_into`](Self::match_ids_into) and [`find_all_into`](Self::find_all_into)
/// reuse caller-owned buffers. Their batch counterparts store all rows in
/// one vector and write a separate table of row offsets.
///
/// # Thread Safety
///
/// `Matcher` is [`Send`] and [`Sync`]. Cloning shares the compiled dictionary.
/// Queries reuse thread-local scratch space. Batch methods preserve input
/// order and run on the calling thread. Independent workers can share one
/// matcher and process separate batches concurrently.
///
/// # Performance
///
/// - **Build once.** Compilation chooses indexes for the rule set. Reuse
///   the matcher across requests to amortize validation and index construction.
/// - **Request only the evidence you need.** [`is_match`](Self::is_match)
///   and [`find_any`](Self::find_any) can stop at a conclusive witness.
///   A finite maximum or veto may require reading the entire document.
/// - **Reuse shared work.** Compatible pipelines can share transformed
///   prefixes. The matcher can skip stages that leave an input unchanged.
/// - **Choose the batch layout.** [`batch_match_ids_into`](Self::batch_match_ids_into)
///   avoids returning a separate vector per document. Give each worker its
///   own output buffers when processing batches concurrently.
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{Matcher, Transform};
///
/// let matcher = Matcher::builder()
///     .add_literal(7, Transform::NORMALIZE, "rain")
///     .add_expression(9, Transform::NONE, "high&wind~calm")
///     .build()
///     .unwrap();
///
/// let text = "Rain and high wind";
/// let hit = matcher.find(text).unwrap();
/// assert_eq!(matcher.rule(hit.id).unwrap().text, "rain");
/// assert_eq!(&text[hit.range()], "Rain");
///
/// let worker = matcher.clone();
/// let task = std::thread::spawn(move || worker.is_match("high wind"));
/// assert!(!matcher.is_match("calm"));
/// assert!(task.join().unwrap());
/// ```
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
    /// Starts an empty [`MatcherBuilder`].
    ///
    /// Add one or more rules, then call [`MatcherBuilder::build`] once to validate
    /// the dictionary and compile the search indexes.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let mut builder = Matcher::builder();
    /// for (id, word) in [(10, "red"), (20, "blue")] {
    ///     builder = builder.add_literal(id, Transform::NONE, word);
    /// }
    /// let matcher = builder.build().unwrap();
    /// assert_eq!(matcher.find_any("blue"), Some(20));
    /// ```
    pub fn builder<'a>() -> MatcherBuilder<'a> {
        MatcherBuilder::new()
    }

    /// Looks up a compiled rule by its caller-assigned ID.
    ///
    /// The returned [`Rule`] borrows the original text from the matcher. It
    /// preserves the transform and the distinction between literal and expression
    /// input. Returns `None` if no rule with this ID survived compilation.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, RuleKind, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(42, Transform::NORMALIZE, "Ａ&B")
    ///     .build()
    ///     .unwrap();
    ///
    /// let id = matcher.find_any("a&b").unwrap();
    /// let rule = matcher.rule(id).unwrap();
    /// assert_eq!(rule.kind, RuleKind::Literal);
    /// assert_eq!(rule.text, "Ａ&B");
    /// assert_eq!(rule.transform, Transform::NORMALIZE);
    /// assert!(matcher.rule(99).is_none());
    /// ```
    pub fn rule(&self, id: RuleId) -> Option<Rule<'_>> {
        self.compiled.rule(id)
    }

    /// Estimates the heap storage retained by the compiled dictionary, in bytes.
    ///
    /// Available with the `diagnostics` feature. Use this estimate to compare
    /// dictionaries built with the same configuration. It excludes query scratch
    /// space, result vectors and temporary allocations during compilation.
    /// Clones report the same shared dictionary, so count it only once.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NONE, "hello")
    ///     .build()
    ///     .unwrap();
    /// assert_eq!(matcher.heap_bytes(), matcher.clone().heap_bytes());
    /// ```
    #[cfg(feature = "diagnostics")]
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.compiled.heap_bytes()
    }

    /// Returns `true` if at least one complete rule is satisfied.
    ///
    /// Use this when the identity and position of the match are unnecessary.
    /// A positive hit alone may be insufficient. A later veto or an exceeded
    /// count limit can still rule out a candidate. Empty input returns `false`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(4, Transform::NONE, "apple&pie~sold out")
    ///     .build()
    ///     .unwrap();
    ///
    /// assert!(matcher.is_match("pie with apple"));
    /// assert!(!matcher.is_match("apple pie sold out"));
    /// assert!(!matcher.is_match(""));
    /// ```
    pub fn is_match(&self, text: &str) -> bool {
        self.compiled.is_match(text)
    }

    /// Returns the ID of any satisfied rule, or `None` if no rule matches.
    ///
    /// When several rules match, the selection is unspecified. Use
    /// [`find`](Self::find) for deterministic ordering by source position, or
    /// [`match_ids`](Self::match_ids) for every matching ID.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NONE, "cat")
    ///     .add_literal(2, Transform::NONE, "dog")
    ///     .build()
    ///     .unwrap();
    ///
    /// assert!(matches!(matcher.find_any("dog and cat"), Some(1 | 2)));
    /// assert_eq!(matcher.find_any("fox"), None);
    /// ```
    pub fn find_any(&self, text: &str) -> Option<RuleId> {
        self.compiled.find_any(text)
    }

    /// Returns each satisfied rule ID once, in unspecified order.
    ///
    /// Repeated occurrences contribute to the rule's conditions but never
    /// duplicate its ID in the result. Distinct IDs can match the same text.
    /// An input with no matches yields an empty vector.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(10, Transform::NONE, "ha")
    ///     .add_expression(20, Transform::NONE, "ha{2,}")
    ///     .build()
    ///     .unwrap();
    ///
    /// let mut ids = matcher.match_ids("hahaha");
    /// ids.sort_unstable();
    /// assert_eq!(ids, [10, 20]);
    /// ```
    pub fn match_ids(&self, text: &str) -> Vec<RuleId> {
        let mut results = Vec::new();
        self.match_ids_into(text, &mut results);
        results
    }

    /// Replaces `output` with the IDs returned by [`match_ids`](Self::match_ids).
    ///
    /// The vector is cleared before every query, including an empty input or a
    /// miss. Existing capacity can be reused. Each ID occurs at most once and
    /// the order is unspecified.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(5, Transform::NONE, "urgent")
    ///     .build()
    ///     .unwrap();
    ///
    /// let mut ids = Vec::with_capacity(8);
    /// matcher.match_ids_into("urgent, urgent", &mut ids);
    /// assert_eq!(ids, [5]);
    /// matcher.match_ids_into("routine", &mut ids);
    /// assert!(ids.is_empty());
    /// ```
    pub fn match_ids_into(&self, text: &str, output: &mut Vec<RuleId>) {
        output.clear();
        self.compiled.append_match_ids(text, output);
    }

    /// Returns the earliest proof of a satisfied rule, or `None` on a miss.
    ///
    /// Proofs compare by start offset, then end offset, then rule ID, all in
    /// ascending order. A proof spans the evidence needed to meet the required
    /// minimums. Gaps between terms are included. Optional terms do not extend
    /// the span, and vetoes still apply to the entire document.
    ///
    /// [`Match::range`] gives a half-open UTF-8 byte range in the original
    /// `text`, even if the search used a transformed view.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(8, Transform::NORMALIZE, "red&blue~green")
    ///     .add_literal(1, Transform::NONE, "blue")
    ///     .build()
    ///     .unwrap();
    ///
    /// let text = "色 Red and blue!";
    /// let hit = matcher.find(text).unwrap();
    /// assert_eq!(hit.id, 8);
    /// assert_eq!(&text[hit.range()], "Red and blue");
    /// assert_eq!(matcher.find("red and blue and green").unwrap().id, 1);
    /// ```
    pub fn find(&self, text: &str) -> Option<Match> {
        self.compiled.find(text)
    }

    /// Returns one earliest proof per satisfied rule, in unspecified order.
    ///
    /// Repeated matches of the same rule yield a single [`Match`]. Proofs of
    /// different rules may overlap. Each range indexes the original input.
    /// Use [`find`](Self::find) if only the earliest proof overall is needed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NONE, "cat")
    ///     .add_literal(2, Transform::NONE, "catalog")
    ///     .build()
    ///     .unwrap();
    ///
    /// let text = "catalog of cats";
    /// let mut hits = matcher.find_all(text);
    /// hits.sort_unstable_by_key(|hit| hit.id);
    /// assert_eq!(hits.len(), 2);
    /// assert_eq!(hits[0].range(), 0..3);
    /// assert_eq!(hits[1].range(), 0..7);
    /// ```
    pub fn find_all(&self, text: &str) -> Vec<Match> {
        let mut output = Vec::new();
        self.find_all_into(text, &mut output);
        output
    }

    /// Replaces `output` with the proofs returned by [`find_all`](Self::find_all).
    ///
    /// The vector can reuse its capacity across documents. Each [`Match`] owns
    /// its ID and offsets. Apply those offsets to the document that produced
    /// the match. An empty input clears all previous results.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(3, Transform::DELETE, "ab")
    ///     .build()
    ///     .unwrap();
    ///
    /// let mut hits = Vec::new();
    /// let text = "猫a-b";
    /// matcher.find_all_into(text, &mut hits);
    /// assert_eq!(&text[hits[0].range()], "a-b");
    /// matcher.find_all_into("", &mut hits);
    /// assert!(hits.is_empty());
    /// ```
    pub fn find_all_into(&self, text: &str, output: &mut Vec<Match>) {
        output.clear();
        self.compiled.append_find_all(text, output);
    }
}
