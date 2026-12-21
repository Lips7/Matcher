use std::{error::Error, fmt};

use crate::views::ProcessType;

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

/// Truth table indexed by (left word edge, right word edge).
pub(crate) type Guard = u8;
pub(crate) const UNCONDITIONAL: Guard = 0b1111;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Alternative {
    pub literal: String,
    pub guard: Guard,
}

pub(crate) struct Segment {
    pub alternatives: Vec<Alternative>,
    pub threshold: usize,
    pub negative: bool,
}

pub(crate) fn parse(expression: &str, pipeline: ProcessType) -> Result<Vec<Segment>, RuleError> {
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
    pipeline: ProcessType,
) -> Result<(), RuleError> {
    let mut alternatives = Vec::with_capacity(1);
    for alternative in segment.split('|') {
        let (left, literal) = alternative
            .strip_prefix(r"\b")
            .map_or((false, alternative), |literal| (true, literal));
        let (right, literal) = literal
            .strip_suffix(r"\b")
            .map_or((false, literal), |literal| (true, literal));
        if literal.is_empty() {
            return Err(RuleError::EmptyAlternative);
        }
        let literal = pipeline.apply(literal).into_owned();
        if literal.is_empty() {
            return Err(RuleError::EmptyTransformedLiteral);
        }
        let left = if left { 0b1010 } else { UNCONDITIONAL };
        let right = if right { 0b1100 } else { UNCONDITIONAL };
        alternatives.push(Alternative {
            literal,
            guard: left & right,
        });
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
