#![doc = include_str!("../README.md")]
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

mod batch;
mod builder;
mod compiler;
mod matcher;
mod query;
mod search;
mod syntax;
mod views;

use std::sync::Arc;

pub use builder::MatcherBuilder;
use compiler::Compiled;
#[cfg(feature = "bindings")]
#[doc(hidden)]
pub use compiler::table::{RuleField, RuleFields};
pub use syntax::RuleError;
pub use views::Transform;

/// Caller-provided identifier, unique within a matcher.
pub type RuleId = u32;

/// The builder entry point used to define a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleKind {
    /// Text passed to `add_literal`, interpreted verbatim.
    Literal,
    /// Text passed to `add_expression`, interpreted as a rule expression.
    Expression,
}

/// Metadata preserving the builder entry point and original, untransformed text.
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

/// One rule's earliest proof in the original input.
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
    /// Returns the half-open byte range in the original input.
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}

/// Compilation diagnostics. Invalid individual rules are skipped with a warning.
/// Building fails if no valid rule remains or an index cannot be constructed.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum MatcherError {
    AutomatonBuild { reason: String },
    InvalidTable { reason: String },
    InvalidTransform { bits: u16 },
    EmptyPatterns,
    InvalidRule { id: RuleId, reason: RuleError },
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

/// Immutable compiled rules. Clones share the compiled storage and can be used
/// concurrently. Queries reuse thread-local scratch space.
#[derive(Clone)]
pub struct Matcher {
    compiled: Arc<Compiled>,
}

impl std::fmt::Debug for Matcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Matcher(rules={})", self.compiled.rule_count())
    }
}

impl Matcher {
    /// Returns the original metadata for an ID, or `None` if it is unknown.
    pub fn rule(&self, id: RuleId) -> Option<Rule<'_>> {
        self.compiled.rule(id)
    }

    /// Estimated retained dictionary storage for benchmarks.
    #[cfg(feature = "diagnostics")]
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.compiled.heap_bytes()
    }
}
