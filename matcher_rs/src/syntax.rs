pub(crate) mod boundary;
use std::{error::Error, fmt};

pub(crate) use boundary::{Guard, UNCONDITIONAL};

use crate::views::Transform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    EmptyAlternative,
    MissingPositiveSegment,
    EmptyTransformedLiteral,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyAlternative => "empty rule alternative",
            Self::MissingPositiveSegment => "rule requires at least one positive segment",
            Self::EmptyTransformedLiteral => "a rule literal transforms to empty text",
        })
    }
}

impl Error for RuleError {}

// An empty first alternative was invalid in the original grammar. Reserve
// this prefix for a whole literal so existing expressions keep their meaning.
pub(crate) const LITERAL_PREFIX: &str = "|=";

pub(crate) fn needs_quoting(text: &str) -> bool {
    text.contains(['&', '~', '|']) || text.starts_with(r"\b") || text.ends_with(r"\b")
}

#[inline]
fn quoted_literal(expression: &str) -> Option<&str> {
    expression.strip_prefix(LITERAL_PREFIX)
}

#[inline]
pub(crate) fn literal_text(expression: &str) -> &str {
    quoted_literal(expression).unwrap_or(expression)
}

pub(crate) fn plain_literal(expression: &str) -> Option<&str> {
    let text = quoted_literal(expression)
        .or_else(|| (!needs_quoting(expression)).then_some(expression))?;
    (!text.is_empty()).then_some(text)
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Alternative {
    pub literal: String,
    pub guard: Guard,
}

impl Alternative {
    fn new(text: &str, guard: Guard, pipeline: Transform) -> Result<Self, RuleError> {
        if text.is_empty() {
            return Err(RuleError::EmptyAlternative);
        }
        let literal = pipeline.apply(text).into_owned();
        if literal.is_empty() {
            return Err(RuleError::EmptyTransformedLiteral);
        }
        Ok(Self { literal, guard })
    }
}

pub(crate) struct Segment {
    pub alternatives: Vec<Alternative>,
    pub threshold: usize,
    pub negative: bool,
}

pub(crate) fn is_direct(segments: &[Segment]) -> bool {
    matches!(segments, [s] if !s.negative && s.threshold == 1 &&
        s.alternatives.iter().all(|t| t.guard == UNCONDITIONAL))
}

pub(crate) fn parse(expression: &str, pipeline: Transform) -> Result<Vec<Segment>, RuleError> {
    if let Some(text) = quoted_literal(expression) {
        return Ok(vec![Segment {
            alternatives: vec![Alternative::new(text, UNCONDITIONAL, pipeline)?],
            threshold: 1,
            negative: false,
        }]);
    }
    let mut segments = Vec::with_capacity(1);
    let mut from = 0;
    let mut negative = false;
    for (at, operator) in expression.match_indices(['&', '~']) {
        if at != 0 || operator != "~" {
            push_segment(&mut segments, &expression[from..at], negative, pipeline)?;
        }
        from = at + 1;
        negative = operator == "~";
    }
    push_segment(&mut segments, &expression[from..], negative, pipeline)?;

    if segments.iter().all(|s| s.negative) {
        return Err(RuleError::MissingPositiveSegment);
    }
    segments
        .sort_unstable_by(|a, b| (a.negative, &a.alternatives).cmp(&(b.negative, &b.alternatives)));
    // Vec::dedup_by passes the entry it retains as the second argument.
    segments.dedup_by(|a, b| {
        if a.negative != b.negative || a.alternatives != b.alternatives {
            return false;
        }
        b.threshold += 1;
        true
    });
    Ok(segments)
}

fn push_segment(
    segments: &mut Vec<Segment>,
    segment: &str,
    negative: bool,
    pipeline: Transform,
) -> Result<(), RuleError> {
    let mut alternatives = Vec::with_capacity(1);
    for alternative in segment.split('|') {
        let (literal, guard) = boundary::parse(alternative);
        alternatives.push(Alternative::new(literal, guard, pipeline)?);
    }
    alternatives.sort_unstable_by(|a, b| a.literal.cmp(&b.literal));
    alternatives.dedup_by(|a, b| {
        if a.literal != b.literal {
            return false;
        }
        b.guard |= a.guard;
        true
    });
    segments.push(Segment {
        negative,
        alternatives,
        threshold: 1,
    });
    Ok(())
}
