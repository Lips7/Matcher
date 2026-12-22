pub(crate) mod boundary;
use std::{error::Error, fmt};

pub(crate) use boundary::{Guard, UNCONDITIONAL};

use crate::views::Transform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    EmptyAlternative,
    InvalidCount,
    MissingPositiveSegment,
    EmptyTransformedLiteral,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidCount => "invalid occurrence count",
            Self::EmptyAlternative => "empty rule alternative",
            Self::MissingPositiveSegment => "rule requires at least one positive segment",
            Self::EmptyTransformedLiteral => "a rule literal transforms to empty text",
        })
    }
}

impl Error for RuleError {}

pub(crate) fn has_syntax(text: &str) -> bool {
    text.contains(['&', '~', '|', '{', '}']) || text.starts_with(r"\b") || text.ends_with(r"\b")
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

pub(crate) fn parse(
    kind: crate::RuleKind,
    expression: &str,
    pipeline: Transform,
) -> Result<Vec<Segment>, RuleError> {
    if kind == crate::RuleKind::Literal {
        return Ok(vec![Segment {
            alternatives: vec![Alternative::new(expression, UNCONDITIONAL, pipeline)?],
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
    // Conjunction is idempotent, including after normalization. Keep the
    // strongest lower bound and the earliest veto for equivalent terms.
    segments.dedup_by(|a, b| {
        if a.negative != b.negative || a.alternatives != b.alternatives {
            return false;
        }
        b.threshold = if b.negative {
            b.threshold.min(a.threshold)
        } else {
            b.threshold.max(a.threshold)
        };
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
    let (segment, min, max) = bounds(segment)?;
    if negative && (max.is_some() || min == 0) {
        return Err(RuleError::InvalidCount);
    }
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
    // An upper bound is a veto on the next occurrence, including late hits.
    if let Some(max) = max {
        let threshold = max.checked_add(1).ok_or(RuleError::InvalidCount)?;
        if min == 0 {
            segments.push(Segment {
                negative: true,
                alternatives,
                threshold,
            });
            return Ok(());
        }
        segments.push(Segment {
            negative: true,
            alternatives: alternatives.clone(),
            threshold,
        });
    }
    segments.push(Segment {
        negative,
        alternatives,
        threshold: min,
    });
    Ok(())
}

fn bounds(segment: &str) -> Result<(&str, usize, Option<usize>), RuleError> {
    fn number(s: &str) -> Result<usize, RuleError> {
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(RuleError::InvalidCount);
        }
        s.parse().map_err(|_| RuleError::InvalidCount)
    }
    let Some(at) = segment.find(['{', '}']) else {
        return Ok((segment, 1, None));
    };
    let count = segment[at..]
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .ok_or(RuleError::InvalidCount)?;
    let (min, max) = match count.split_once(',') {
        Some((min, "")) => (number(min)?, None),
        Some((min, max)) => (number(min)?, Some(number(max)?)),
        None => {
            let n = number(count)?;
            (n, Some(n))
        }
    };
    if max.is_some_and(|n| n < min) || (min == 0 && max.is_none()) {
        return Err(RuleError::InvalidCount);
    }
    Ok((&segment[..at], min, max))
}
