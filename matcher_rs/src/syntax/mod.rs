pub(crate) mod boundary;
use std::{cmp::Reverse, collections::BTreeMap, error::Error, fmt};

pub(crate) use boundary::{Guard, UNCONDITIONAL};

use crate::views::Transform;

/// The reason a literal or expression was rejected during compilation.
///
/// A malformed alternative invalidates its entire rule. Other valid rules
/// can still build a matcher. When none survive, inspect
/// [`MatcherError::InvalidRule`](crate::MatcherError::InvalidRule) for the
/// rule ID and this reason. Include a wildcard arm when matching this enum
/// to allow new diagnostics in later versions.
///
/// # Examples
///
/// Normalization can turn two different spellings into a contradiction.
///
/// ```rust
/// use matcher_rs::{Matcher, MatcherError, RuleError, Transform};
///
/// let result = Matcher::builder()
///     .add_expression(5, Transform::NORMALIZE, "A~a")
///     .build();
/// assert!(matches!(result, Err(MatcherError::InvalidRule {
///     id: 5, reason: RuleError::Unsatisfiable,
/// })));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleError {
    /// An empty literal, an empty branch such as `a||b`, or a boundary
    /// marker with no text to guard.
    EmptyAlternative,
    /// Malformed or out-of-range count, reversed bounds, `{0,}`, or a count
    /// attached to a veto. A finite maximum must be less than [`u32::MAX`]
    /// so the next occurrence can signal overflow of the allowed count.
    InvalidCount,
    /// The compiler proved a conflict between required and forbidden hits
    /// or incompatible occurrence limits, as in `a|b~a~b` or `x{2}&x{1}`.
    /// A shared maximum counts once when covering the alternatives of a
    /// required segment. For example, `a|b|c|d{3}&a|b{0,1}&c|d{0,1}&a|c{0,1}`
    /// can supply at most two hits. Validation does not attempt a general
    /// satisfiability proof. An accepted rule can still be impossible to match.
    Unsatisfiable,
    /// No segment requires a hit. A veto such as `~draft` or an upper bound
    /// such as `draft{0,2}` needs a positive condition alongside it.
    MissingPositiveSegment,
    /// A nonempty alternative became empty after its rule transforms,
    /// for example a lone combining accent under [`Transform::DIACRITIC`].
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

pub(crate) fn is_literal(kind: crate::RuleKind, text: &str) -> bool {
    kind == crate::RuleKind::Literal
        || !(text.contains(['&', '~', '|', '{', '}'])
            || text.starts_with(r"\b")
            || text.ends_with(r"\b"))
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
    if is_literal(kind, expression) {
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
    // Without an upper bound, no occurrence can invalidate a condition.
    if conditions.iter().all(|c| c.max.is_none()) {
        return Ok(());
    }
    // A required alternative cannot occur if all its edge classes are
    // forbidden by zero-count conditions for the same literal.
    let mut forbidden = BTreeMap::<&str, Guard>::new();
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
        // Remove forbidden edge classes only for this proof. The original
        // alternatives still define the rule and its occurrence counts.
        let remaining = required.alternatives.iter().filter_map(|term| {
            let excluded = forbidden.get(term.literal.as_str()).copied().unwrap_or(0);
            let guard = term.guard & !excluded;
            (guard != 0).then_some((term.literal.as_str(), guard))
        });
        // Only zero-count conditions can prevent a single occurrence.
        // Their combined edge guards are already accounted for above.
        if remaining.clone().next().is_none() {
            return Err(RuleError::Unsatisfiable);
        }
        if required.min == 1 {
            continue;
        }
        let limits = conditions.iter().filter_map(|c| {
            c.max
                .filter(|&max| max > 0 && max < required.min)
                .map(|max| (c, max))
        });
        if limits.clone().next().is_some()
            && insufficient(remaining.collect(), limits, required.min)
        {
            return Err(RuleError::Unsatisfiable);
        }
    }
    Ok(())
}

// Each alternative needs at least one covering limit. Alternatives covered by
// exactly the same limits impose a single obligation, even in a large OR group.
fn insufficient<'a>(
    terms: Vec<(&str, Guard)>,
    limits: impl Iterator<Item = (&'a Condition, u32)>,
    minimum: u32,
) -> bool {
    let mut choices = vec![Vec::new(); terms.len()];
    let mut costs = Vec::new();
    for (upper, max) in limits {
        let mut covered = 0;
        for alt in &upper.alternatives {
            let Ok(i) = terms.binary_search_by_key(&alt.literal.as_str(), |t| t.0) else {
                continue;
            };
            if terms[i].1 & !alt.guard == 0 {
                choices[i].push(costs.len());
                covered += 1;
            }
        }
        if covered == terms.len() {
            return true;
        }
        costs.push((max, covered));
    }
    if choices.iter().any(Vec::is_empty) {
        return false;
    }
    choices.sort_unstable();
    choices.dedup();

    // A term covered by only one limit forces that limit into every cover.
    // Remove everything it covers before bounding the overlap search.
    let mut forced = vec![false; costs.len()];
    let mut budget = minimum;
    for options in &choices {
        if let [i] = options[..] {
            forced[i] = true;
            budget = budget.saturating_sub(costs[i].0);
        }
    }
    if budget == 0 {
        return false;
    }
    choices.retain(|options| !options.iter().any(|&i| forced[i]));
    if choices.is_empty() {
        return true;
    }

    // Pay each shared limit once. For small overlapping sets, try every
    // cover so an extra constraint cannot displace a cheaper proof.
    const EXACT_BITS: usize = 12;
    if choices.len() <= EXACT_BITS {
        let mut masks = vec![0usize; costs.len()];
        for (bit, options) in choices.iter().enumerate() {
            for &i in options {
                masks[i] |= 1 << bit;
            }
        }
        let mut best = vec![budget; 1 << choices.len()];
        best[0] = 0;
        for pending in 1..best.len() {
            let first = pending.trailing_zeros() as usize;
            for &i in &choices[first] {
                let cost = costs[i].0.saturating_add(best[pending & !masks[i]]);
                best[pending] = best[pending].min(cost);
            }
        }
        return best[best.len() - 1] < budget;
    }

    // Bound compilation work for large sets. Any cover proves an upper
    // bound, even when it isn't the cheapest one.
    let mut totals = vec![0u32; costs.len()];
    for options in choices {
        let &group = options
            .iter()
            .min_by_key(|&&i| (Reverse(costs[i].1), costs[i].0))
            .unwrap();
        let cap = options.iter().map(|&i| costs[i].0).min().unwrap();
        totals[group] = totals[group].saturating_add(cap).min(costs[group].0);
    }
    totals.into_iter().fold(0u32, u32::saturating_add) < budget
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
