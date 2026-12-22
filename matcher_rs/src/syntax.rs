pub(crate) mod boundary;
use std::{error::Error, fmt};

pub(crate) use boundary::{Guard, UNCONDITIONAL};

use crate::views::Transform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    EmptyAlternative,
    InvalidCount,
    Unsatisfiable,
    MissingPositiveSegment,
    EmptyTransformedLiteral,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unsatisfiable => "conflicting occurrence limits",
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
        let (literal, left, right) = pipeline.rule_literal(text);
        let mut guard = guard;
        if left {
            guard &= boundary::LEFT;
        }
        if right {
            guard &= boundary::RIGHT;
        }
        if literal.is_empty() {
            return Err(RuleError::EmptyTransformedLiteral);
        }
        let guard = boundary::normalize(guard, &literal);
        Ok(Self { literal, guard })
    }
}

struct Condition {
    alternatives: Vec<Alternative>,
    min: u32,
    max: Option<u32>,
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
    let mut conditions = Vec::new();
    let mut from = 0;
    let mut negative = false;
    for (at, operator) in expression.match_indices(['&', '~']) {
        if at != 0 || operator != "~" {
            conditions.push(condition(&expression[from..at], negative, pipeline)?);
        }
        from = at + 1;
        negative = operator == "~";
    }
    conditions.push(condition(&expression[from..], negative, pipeline)?);
    normalize_conditions(&mut conditions)?;
    compile_conditions(conditions)
}

// Intersect equivalent conditions after normalizing both literals and guards.
// Only the compiler needs separate positive and veto subscribers.
fn normalize_conditions(conditions: &mut Vec<Condition>) -> Result<(), RuleError> {
    conditions.sort_unstable_by(|a, b| a.alternatives.cmp(&b.alternatives));
    conditions.dedup_by(|a, b| {
        if a.alternatives != b.alternatives {
            return false;
        }
        b.min = b.min.max(a.min);
        b.max = match (a.max, b.max) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        };
        true
    });
    // A required alternative cannot occur if all its edge classes are
    // forbidden by zero-count conditions for the same literal.
    let mut forbidden = std::collections::BTreeMap::<&str, Guard>::new();
    for condition in conditions.iter() {
        if condition.max.is_some_and(|max| condition.min > max) {
            return Err(RuleError::Unsatisfiable);
        }
        if condition.max == Some(0) {
            for alternative in &condition.alternatives {
                *forbidden.entry(&alternative.literal).or_default() |= alternative.guard;
            }
        }
    }
    for required in conditions.iter().filter(|c| c.min > 0) {
        // A positive condition cannot exceed a bound covering all of its
        // remaining alternatives. Zero bounds are already in forbidden.
        for upper in conditions
            .iter()
            .filter(|c| c.max.is_some_and(|m| m < required.min))
        {
            let covered = required.alternatives.iter().all(|term| {
                let excluded = forbidden.get(term.literal.as_str()).copied().unwrap_or(0);
                let guard = upper
                    .alternatives
                    .iter()
                    .find(|a| a.literal == term.literal)
                    .map_or(0, |a| a.guard);
                term.guard & !(guard | excluded) == 0
            });
            if covered {
                return Err(RuleError::Unsatisfiable);
            }
        }
    }
    Ok(())
}

// Translate inclusive occurrence limits into positive and veto segments.
fn compile_conditions(conditions: Vec<Condition>) -> Result<Vec<Segment>, RuleError> {
    let mut segments = Vec::with_capacity(conditions.len());
    let mut vetoes = Vec::new();
    for Condition {
        alternatives,
        min,
        max,
    } in conditions
    {
        if let Some(max) = max {
            // bounds() reserves one count above every finite maximum.
            let threshold = (max + 1) as usize;
            if min == 0 {
                vetoes.push(Segment {
                    negative: true,
                    alternatives,
                    threshold,
                });
                continue;
            }
            vetoes.push(Segment {
                negative: true,
                alternatives: alternatives.clone(),
                threshold,
            });
        }
        segments.push(Segment {
            negative: false,
            alternatives,
            threshold: min as usize,
        });
    }
    if segments.is_empty() {
        return Err(RuleError::MissingPositiveSegment);
    }
    segments.extend(vetoes);
    Ok(segments)
}

fn condition(segment: &str, negative: bool, pipeline: Transform) -> Result<Condition, RuleError> {
    let (segment, min, max) = if negative {
        if segment.contains(['{', '}']) {
            return Err(RuleError::InvalidCount);
        }
        (segment, 0, Some(0))
    } else {
        bounds(segment)?
    };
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
    Ok(Condition {
        alternatives,
        min,
        max,
    })
}

fn bounds(segment: &str) -> Result<(&str, u32, Option<u32>), RuleError> {
    fn number(s: &str) -> Result<u32, RuleError> {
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
    if max.is_some_and(|n| n < min || n == u32::MAX) || (min == 0 && max.is_none()) {
        return Err(RuleError::InvalidCount);
    }
    Ok((&segment[..at], min, max))
}
