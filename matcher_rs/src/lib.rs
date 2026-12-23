#![warn(missing_docs)]
#![cfg_attr(
    all(
        matcher_nightly_sve,
        target_arch = "aarch64",
        not(target_vendor = "apple")
    ),
    feature(stdarch_aarch64_sve)
)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]
//! Multi-pattern search over Unicode text with logical rules, per-rule
//! transformations and matches in original UTF-8 coordinates.
//!
//! Use [`Matcher::builder`] to compile a dictionary once. Share the resulting
//! [`Matcher`] across documents and threads. Three choices determine the
//! behavior of a search.
//!
//! - **Rule syntax** — [`add_literal`](MatcherBuilder::add_literal) searches
//!   for a whole string. [`add_expression`](MatcherBuilder::add_expression)
//!   supports alternatives, conjunctions, vetoes, counts and word guards.
//! - **Text transformations** — Each rule selects a [`Transform`]. For example,
//!   [`Transform::NORMALIZE`] folds case and character width, while
//!   [`Transform::VARIANT`] unifies configured CJK variants.
//! - **Results** — Ask for a boolean, one or more [rule IDs](RuleId), or
//!   [source spans](Match) that you can use to highlight the original text.
//!
//! # Quick Start
//!
//! ```rust
//! use matcher_rs::{Matcher, Transform};
//!
//! let matcher = Matcher::builder()
//!     .add_literal(1, Transform::NONE, "AT&T")
//!     .add_expression(2, Transform::NORMALIZE, "apple&pie~spoiled")
//!     .add_literal(3, Transform::VARIANT | Transform::DELETE, "测试")
//!     .build()
//!     .unwrap();
//!
//! // Literal rules preserve operator characters.
//! assert_eq!(matcher.find_any("AT&T"), Some(1));
//! assert!(matcher.is_match("PIE made with apples"));
//! assert!(!matcher.is_match("apple pie, spoiled"));
//!
//! // A transformed hit still selects the original spelling and punctuation.
//! let text = "一次測-試。";
//! let hit = matcher.find(text).unwrap();
//! assert_eq!(&text[hit.range()], "測-試");
//! assert_eq!(matcher.rule(hit.id).unwrap().text, "测试");
//! ```
//!
//! # Choosing a Query
//!
//! | Result | One document | Multiple documents |
//! | --- | --- | --- |
//! | Any rule matches | [`Matcher::is_match`] | [`Matcher::batch_is_match`] |
//! | One satisfied ID | [`Matcher::find_any`] | [`Matcher::batch_find_any`] |
//! | All satisfied IDs | [`Matcher::match_ids`] | [`Matcher::batch_match_ids`] |
//! | Earliest proof | [`Matcher::find`] | [`Matcher::batch_find`] |
//! | Earliest proof per rule | [`Matcher::find_all`] | [`Matcher::batch_find_all`] |
//!
//! [`Matcher::find_any`] can choose any satisfied rule. For a deterministic
//! highlight, [`Matcher::find`] minimizes `(start, end, id)`. Exhaustive
//! queries return each rule once, in unspecified order. Batch queries preserve
//! document order and keep counts and vetoes local to each document.
//!
//! Use [`Matcher::match_ids_into`] or [`Matcher::find_all_into`] to reuse an
//! output vector. Their [ID](Matcher::batch_match_ids_into) and
//! [span](Matcher::batch_find_all_into) batch counterparts store rows in a
//! flat vector with a separate offset table.
//!
//! # Building a Dictionary
//!
//! [`MatcherBuilder`] accepts owned or borrowed strings. On
//! [`build`](MatcherBuilder::build), the first valid definition of each ID
//! wins. Invalid rules and duplicates produce a bounded warning. If no rule
//! survives, construction returns a [`MatcherError`]. See [`RuleError`] for
//! individual syntax and count failures.
//!
//! [`Matcher::rule`] returns the original [`Rule`] and its [`RuleKind`].
//! With `serde` enabled, the matcher can round-trip its accepted rules as
//! a sequence of objects. Loading recompiles the indexes.
//!
//! # Safety
//!
//! ## Concurrent Queries
//!
//! [`Matcher`] is [`Send`] and [`Sync`]. Its clones share immutable compiled
//! data. Each thread borrows its own scratch storage for the duration of a
//! query. Returned [`Match`] values contain only IDs and byte offsets, so a
//! subsequent query cannot invalidate them.
//!
//! ## UTF-8 and Vectorized Scans
//!
//! The public API takes safe Rust strings and slices. Internally, mapping
//! tables validate offsets and UTF-8 boundaries before unchecked lookups.
//! SIMD routines run only when their instructions are available for the
//! target or detected CPU. Loads stay within initialized input, and output
//! lengths cover only bytes the routine has written.
//!
//! # Feature Flags
//!
//! The default build uses stable Rust 1.91 or newer. All features are opt-in.
//!
//! | Feature | Effect |
//! | --- | --- |
//! | `serde` | Serialize and deserialize [`Matcher`] and [`Transform`]. Serialize [`Rule`] and [`Match`]. |
//! | `diagnostics` | Adds `Matcher::heap_bytes` for estimating retained dictionary storage. |
//! | `bindings` | Enables the native bindings' JSON codec and `serde` support. |
//! | `instrumentation` | Adds internal benchmark counters and `diagnostics`. Disable it for timing. |
//!
//! # Terminology
//!
//! | Term | Meaning |
//! | --- | --- |
//! | **Rule** | A caller-assigned ID, a transform and either a literal or an expression. |
//! | **Segment** | A group of alternatives with a shared count bound, separated from other groups by `&` or `~`. |
//! | **Alternative** | One literal with optional word guards inside a segment. |
//! | **View** | One searchable form of a document. [`Transform::DELETE`] searches with and without deletion. |
//! | **Witness** | Any rule known to satisfy every condition in the document. |
//! | **Proof** | A source span covering the required positive evidence for a satisfied rule. |
//!
//! # Migrating from 0.15.5
//!
//! Rebuild dictionaries from their source definitions. Old numeric masks have
//! different meanings. For example, `ProcessType::None` was `1`, which now
//! selects [`Transform::VARIANT`]. [`Transform::NONE`] is zero.
//!
//! | 0.15.5 | 1.0 |
//! | --- | --- |
//! | `SimpleMatcherBuilder::add_word` | [`MatcherBuilder::add_literal`] or [`MatcherBuilder::add_expression`], with the ID first |
//! | `process` | [`Matcher::match_ids`], then [`Matcher::rule`] for metadata |
//! | `process_into` | [`Matcher::match_ids_into`] **replaces** the buffer contents on every call |
//! | `find_match` | [`Matcher::find_any`] for one ID or [`Matcher::find`] for an ordered proof |
//! | `rayon` feature | Schedule batches on your own workers and share the matcher |
//!
//! IDs are global across transforms. The first valid entry wins. Repeated
//! segments now intersect their bounds. To express the old `a&a~b~b`, write
//! `a{2,}&b{0,1}`. See [`Transform`] for the new bit layout.

// Keep the examples shown on crates.io under the same checks as the API docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

// Instrumentation arguments are not evaluated in production or timing builds.
#[cfg(feature = "instrumentation")]
#[doc(hidden)]
pub mod instrumentation;
macro_rules! observe {
    ($key:ident) => {
        observe!($key, 1)
    };
    ($key:ident,$value:expr) => {
        #[cfg(feature = "instrumentation")]
        crate::instrumentation::add(crate::instrumentation::Event::$key, $value)
    };
    (peak $key:ident,$value:expr) => {
        #[cfg(feature = "instrumentation")]
        crate::instrumentation::peak(crate::instrumentation::Event::$key, $value)
    };
}

mod compiler;
mod matcher;
mod query;
mod search;
mod syntax;
mod views;

#[cfg(feature = "bindings")]
#[doc(hidden)]
pub use matcher::table::{RuleField, RuleFields};
pub use matcher::{Matcher, MatcherBuilder};
pub use syntax::RuleError;
pub use views::Transform;

/// A caller-chosen key for a rule in one [`Matcher`].
///
/// Both `0` and [`u32::MAX`] are valid. IDs may be sparse and need not follow
/// insertion order. The first valid definition of an ID wins, even when later
/// definitions use a different [`Transform`]. Two IDs can name identical text.
///
/// Use [`Matcher::rule`] to resolve an ID returned by [`Matcher::find_any`],
/// [`Matcher::match_ids`] or [`Match::id`]. A smaller ID wins the final
/// tie-break in [`Matcher::find`].
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{Matcher, RuleId, Transform};
///
/// let matcher = Matcher::builder()
///     .add_literal(0, Transform::NONE, "open")
///     .add_literal(RuleId::MAX, Transform::NONE, "closed")
///     .build()
///     .unwrap();
/// assert_eq!(matcher.find_any("open"), Some(0));
/// assert_eq!(matcher.find_any("closed"), Some(RuleId::MAX));
/// assert_eq!(matcher.find_any("pending"), None);
/// ```
pub type RuleId = u32;

/// How to interpret [`Rule::text`] when rebuilding a dictionary.
///
/// The kind records the builder call even when the text contains no operators.
/// With the `serde` feature, it selects the key `literal` or `expression` in
/// the serialized rule. Match with a wildcard arm so the table format can
/// gain new rule kinds in future versions.
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{Matcher, RuleKind, Transform};
///
/// let matcher = Matcher::builder()
///     .add_literal(1, Transform::NONE, "red|blue")
///     .add_expression(2, Transform::NONE, "red|blue")
///     .build()
///     .unwrap();
/// assert_eq!(matcher.rule(1).unwrap().kind, RuleKind::Literal);
/// assert_eq!(matcher.rule(2).unwrap().kind, RuleKind::Expression);
/// assert_eq!(matcher.match_ids("red"), [2]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RuleKind {
    /// [`MatcherBuilder::add_literal`] treats operators as ordinary text.
    /// The selected transforms still apply.
    Literal,
    /// [`MatcherBuilder::add_expression`] parses operators before transforming
    /// the individual alternatives.
    Expression,
}

/// A borrowed description of a rule accepted by the compiler.
///
/// [`Matcher::rule`] returns the original spelling, including operators, case
/// and punctuation. The text borrows the matcher and is independent of the
/// document being searched. Copy it with [`str::to_owned`] if it must outlive
/// the matcher. With `serde`, serializing this value writes one rule table row.
///
/// # Examples
///
/// Display the dictionary entry next to the spelling found in a document.
///
/// ```rust
/// use matcher_rs::{Matcher, RuleKind, Transform};
///
/// let matcher = Matcher::builder()
///     .add_literal(7, Transform::NORMALIZE, "AT&T")
///     .build()
///     .unwrap();
/// let text = "Use at&t today";
/// let hit = matcher.find(text).unwrap();
/// let rule = matcher.rule(hit.id).unwrap();
/// assert_eq!(rule.kind, RuleKind::Literal);
/// assert_eq!(rule.text, "AT&T");
/// assert_eq!(&text[hit.range()], "at&t");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule<'a> {
    /// Identifier supplied to the builder.
    pub id: RuleId,
    /// Transform applied to the rule and input.
    pub transform: Transform,
    /// Whether the original text is literal or an expression.
    pub kind: RuleKind,
    /// Original builder text, before transformation.
    pub text: &'a str,
}

/// The original byte span that proves a rule's required conditions.
///
/// [`Matcher::find`] chooses the smallest `(start, end, id)` tuple.
/// [`Matcher::find_all`] returns one earliest proof for each satisfied rule,
/// even if its literal occurs many times. A proof can span intervening text.
/// Optional occurrences never extend the span. A veto anywhere in the document
/// can invalidate an otherwise complete proof.
///
/// A match owns its ID and offsets. Keep the corresponding input to recover
/// the substring. The `serde` feature supports serializing these three fields.
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{Matcher, Transform};
///
/// let matcher = Matcher::builder()
///     .add_expression(3, Transform::NONE, "red&blue~green")
///     .build()
///     .unwrap();
/// let text = "🎨 blue and red, then red";
/// let hit = matcher.find(text).unwrap();
/// assert_eq!(hit.id, 3);
/// assert_eq!(&text[hit.range()], "blue and red");
/// assert_eq!(matcher.find("blue and red, then green"), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Match {
    /// Identifier of the satisfied rule.
    pub id: RuleId,
    /// Inclusive UTF-8 byte offset in the original input.
    pub start: usize,
    /// Exclusive UTF-8 byte offset in the original input.
    pub end: usize,
}

impl Match {
    /// Returns `start..end` for slicing the original UTF-8 document.
    ///
    /// Both endpoints in a matcher-produced result are character boundaries.
    /// A transform may expand one scalar into several searchable characters
    /// or remove characters inside the span. The range still refers to source
    /// bytes. Manually constructed values receive no bounds checks here.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(1, Transform::NORMALIZE, "s{2}")
    ///     .build()
    ///     .unwrap();
    /// let text = "中ß";
    /// let hit = matcher.find(text).unwrap();
    /// assert_eq!(hit.range(), 3..5);
    /// assert_eq!(&text[hit.range()], "ß");
    /// ```
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}

/// A failure to validate a transform, decode a table or build a [`Matcher`].
///
/// # When Does Construction Fail?
///
/// [`MatcherBuilder::build`] skips individual invalid rules and reports a
/// bounded summary on standard error. When every supplied rule fails validation,
/// the error describes one rejected entry. To validate a particular definition
/// in isolation, build a matcher containing just that definition.
///
/// - **Empty dictionary** — [`EmptyPatterns`](Self::EmptyPatterns) indicates
///   an empty builder with no rule to diagnose.
/// - **Rejected definitions** — Inspect [`InvalidRule`](Self::InvalidRule)
///   for a syntax or count error and [`InvalidTransform`](Self::InvalidTransform)
///   for a mask error. A malformed binding table can fail before validation.
/// - **Index failure** — [`AutomatonBuild`](Self::AutomatonBuild) means the
///   search backend could not represent the validated pattern set.
///
/// For an [`InvalidRule`](Self::InvalidRule), [`std::error::Error::source`]
/// exposes the underlying [`RuleError`]. Match additional variants with a
/// wildcard so new diagnostics can be added in future versions.
///
/// # Examples
///
/// ```rust
/// use matcher_rs::{Matcher, MatcherError, RuleError, Transform};
///
/// let result = Matcher::builder()
///     .add_expression(42, Transform::NONE, "cat{3,1}")
///     .build();
/// assert!(matches!(result, Err(MatcherError::InvalidRule {
///     id: 42, reason: RuleError::InvalidCount,
/// })));
/// assert!(matches!(Matcher::builder().build(), Err(MatcherError::EmptyPatterns)));
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum MatcherError {
    /// Construction of a search index failed after rule validation.
    AutomatonBuild {
        /// Diagnostic from the index builder.
        reason: String,
    },
    /// The bindings could not decode the structure of a rule table.
    /// Deserializing via Serde instead uses the deserializer's error type.
    InvalidTable {
        /// Explanation of the malformed table.
        reason: String,
    },
    /// [`Transform::checked`] found unknown bits or both romanization modes.
    InvalidTransform {
        /// The original mask, including any unsupported bits.
        bits: u16,
    },
    /// No scannable pattern was supplied, for example in an empty builder.
    EmptyPatterns,
    /// A rule could not be compiled and no valid rule survived.
    InvalidRule {
        /// Caller-supplied key of the rejected definition.
        id: RuleId,
        /// Why the literal or expression was rejected.
        reason: RuleError,
    },
}

impl std::fmt::Display for MatcherError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTable { reason } => write!(f, "invalid rule table: {reason}"),
            Self::AutomatonBuild { reason } => write!(f, "automaton build failed: {reason}"),
            Self::InvalidTransform { bits } => write!(f, "invalid Transform bits: {bits:#04x}"),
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
