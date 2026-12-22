#![cfg_attr(doctest, doc = include_str!("../README.md"))]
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
pub use syntax::RuleError;
pub use views::Transform;

pub type RuleId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    Literal,
    Expression,
}

/// Metadata preserving the builder entry point and original, untransformed text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule<'a> {
    pub id: RuleId,
    pub transform: Transform,
    pub kind: RuleKind,
    pub text: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Match {
    pub id: RuleId,
    pub start: usize,
    pub end: usize,
}

impl Match {
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum MatcherError {
    AutomatonBuild { reason: String },
    InvalidTransform { bits: u16 },
    DuplicateId { id: RuleId },
    EmptyPatterns,
    InvalidRule { id: RuleId, reason: RuleError },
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
