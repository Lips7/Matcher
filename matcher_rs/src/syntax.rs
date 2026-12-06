use std::{collections::BTreeMap, error::Error, fmt};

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

#[derive(Debug)]
pub enum BuildError {
    NoRules,
    InvalidProcessType {
        id: u32,
        bits: u8,
    },
    InvalidRule {
        id: u32,
        reason: RuleError,
    },
    SearchIndex(aho_corasick::BuildError),
    #[cfg(feature = "_bench")]
    ExperimentalIndex(daachorse::errors::DaachorseError),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRules => f.write_str("provide at least one rule"),
            Self::InvalidProcessType { id, bits } => {
                write!(f, "rule {id} has invalid process type bits {bits:#04x}")
            }
            Self::InvalidRule { id, reason } => write!(f, "rule {id}: {reason}"),
            Self::SearchIndex(error) => write!(f, "building the search index: {error}"),
            #[cfg(feature = "_bench")]
            Self::ExperimentalIndex(error) => write!(f, "building the search index: {error}"),
        }
    }
}

impl Error for BuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidRule { reason, .. } => Some(reason),
            Self::SearchIndex(error) => Some(error),
            _ => None,
        }
    }
}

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
    let mut counts: BTreeMap<(bool, Vec<Alternative>), usize> = BTreeMap::new();
    let mut from = 0;
    let mut negative = false;
    for (at, operator) in expression.match_indices(['&', '~']) {
        if at != 0 || operator != "~" {
            insert_segment(&mut counts, &expression[from..at], negative, pipeline)?;
        }
        from = at + 1;
        negative = operator == "~";
    }
    insert_segment(&mut counts, &expression[from..], negative, pipeline)?;

    if counts.keys().all(|(negative, _)| *negative) {
        return Err(RuleError::MissingPositiveSegment);
    }
    Ok(counts
        .into_iter()
        .map(|((negative, alternatives), threshold)| Segment {
            alternatives,
            threshold,
            negative,
        })
        .collect())
}

fn insert_segment(
    counts: &mut BTreeMap<(bool, Vec<Alternative>), usize>,
    segment: &str,
    negative: bool,
    pipeline: ProcessType,
) -> Result<(), RuleError> {
    let mut literals = BTreeMap::<String, Guard>::new();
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
        *literals.entry(literal).or_default() |= left & right;
    }
    let alternatives = literals
        .into_iter()
        .map(|(literal, guard)| Alternative { literal, guard })
        .collect();
    *counts.entry((negative, alternatives)).or_default() += 1;
    Ok(())
}
