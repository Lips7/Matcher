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
pub(crate) struct Alternative<'a> {
    pub literal: std::borrow::Cow<'a, str>,
    pub guard: Guard,
}

impl<'a> Alternative<'a> {
    fn new(text: &'a str, guard: Guard, pipeline: Transform) -> Result<Self, RuleError> {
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

// The common case is one alternative per segment or one target per pattern.
#[derive(Clone)]
pub(crate) enum Items<T> {
    One(T),
    Many(Box<[T]>),
}
impl<T> std::ops::Deref for Items<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        match self {
            Self::One(item) => std::slice::from_ref(item),
            Self::Many(items) => items,
        }
    }
}

struct Condition<'a> {
    alternatives: Items<Alternative<'a>>,
    min: u32,
    max: Option<u32>,
}

pub(crate) type Parsed<'a> = &'a [Segment<'a>];

pub(crate) struct Segment<'a> {
    pub alternatives: Items<Alternative<'a>>,
    pub threshold: usize,
    pub negative: bool,
}

pub(crate) fn is_direct(segments: &[Segment]) -> bool {
    matches!(segments, [s] if !s.negative && s.threshold == 1 &&
        s.alternatives.iter().all(|t| t.guard == UNCONDITIONAL))
}

// Reuse temporary storage across rules. A rejected rule must leave
// the dictionary's sequence of accepted segments unchanged.
#[derive(Default)]
pub(crate) struct Parser<'a> {
    conditions: Vec<Condition<'a>>,
    vetoes: Vec<Segment<'a>>,
}

impl<'a> Parser<'a> {
    pub(crate) fn parse(
        &mut self,
        kind: crate::RuleKind,
        expression: &'a str,
        pipeline: Transform,
        segments: &mut Vec<Segment<'a>>,
    ) -> Result<(), RuleError> {
        if is_literal(kind, expression) {
            segments.push(Segment {
                alternatives: Items::One(Alternative::new(expression, UNCONDITIONAL, pipeline)?),
                threshold: 1,
                negative: false,
            });
            return Ok(());
        }
        let conditions = &mut self.conditions;
        conditions.clear();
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
        normalize_conditions(conditions)?;
        self.compile_conditions(segments)
    }

    // Translate inclusive occurrence limits into positive and veto segments.
    fn compile_conditions(&mut self, segments: &mut Vec<Segment<'a>>) -> Result<(), RuleError> {
        let start = segments.len();
        let vetoes = &mut self.vetoes;
        vetoes.clear();
        for Condition {
            alternatives,
            min,
            max,
        } in self.conditions.drain(..)
        {
            if let Some(max) = max {
                // bounds() reserves one count above every finite maximum.
                let veto = |alternatives| Segment {
                    negative: true,
                    alternatives,
                    threshold: (max + 1) as usize,
                };
                if min == 0 {
                    vetoes.push(veto(alternatives));
                    continue;
                }
                vetoes.push(veto(alternatives.clone()));
            }
            segments.push(Segment {
                negative: false,
                alternatives,
                threshold: min as usize,
            });
        }
        if segments.len() == start {
            return Err(RuleError::MissingPositiveSegment);
        }
        segments.append(vetoes);
        Ok(())
    }
}

struct Limit {
    condition: usize,
    guard: Guard,
    max: u32,
}

// Intersect equivalent conditions after normalizing both literals and guards.
// Only the compiler needs separate positive and veto subscribers.
fn normalize_conditions(conditions: &mut Vec<Condition>) -> Result<(), RuleError> {
    conditions.sort_unstable_by(|a, b| a.alternatives.cmp(&b.alternatives));
    conditions.dedup_by(|a, b| {
        if *a.alternatives != *b.alternatives {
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
    if conditions
        .iter()
        .any(|c| c.max.is_some_and(|max| c.min > max))
    {
        return Err(RuleError::Unsatisfiable);
    }
    // With only unguarded singleton conditions, equal literals have
    // already been intersected. Distinct literals cannot constrain one
    // another in the alternative coverage checks below.
    if conditions
        .iter()
        .all(|c| matches!(&*c.alternatives, [term] if term.guard == UNCONDITIONAL))
    {
        return Ok(());
    }
    // A required alternative cannot occur if all its edge classes are
    // forbidden by zero-count conditions for the same literal.
    let mut forbidden = BTreeMap::<&str, Guard>::new();
    let largest = conditions.iter().map(|c| c.min).max().unwrap_or(0);
    let mut limits = BTreeMap::<&str, Vec<Limit>>::new();
    for (id, condition) in conditions.iter().enumerate() {
        if condition.max == Some(0) {
            for alternative in &*condition.alternatives {
                *forbidden.entry(&alternative.literal).or_default() |= alternative.guard;
            }
        } else if let Some(max) = condition.max.filter(|&max| max < largest) {
            for term in &*condition.alternatives {
                limits.entry(&term.literal).or_default().push(Limit {
                    condition: id,
                    guard: term.guard,
                    max,
                });
            }
        }
    }
    for required in conditions.iter().filter(|c| c.min > 0) {
        // Remove forbidden edge classes only for this proof. The original
        // alternatives still define the rule and its occurrence counts.
        let remaining = required.alternatives.iter().filter_map(|term| {
            let excluded = forbidden.get(term.literal.as_ref()).copied().unwrap_or(0);
            let guard = term.guard & !excluded;
            (guard != 0).then_some((term.literal.as_ref(), guard))
        });
        // Only zero-count conditions can prevent a single occurrence.
        // Their combined edge guards are already accounted for above.
        if remaining.clone().next().is_none() {
            return Err(RuleError::Unsatisfiable);
        }
        if required.min > 1 && !limits.is_empty() && insufficient(remaining, &limits, required.min)
        {
            return Err(RuleError::Unsatisfiable);
        }
    }
    Ok(())
}

// Each alternative needs at least one covering limit. Alternatives covered by
// exactly the same limits impose a single obligation, even in a large OR group.
fn insufficient<'a>(
    terms: impl Iterator<Item = (&'a str, Guard)>,
    limits: &BTreeMap<&str, Vec<Limit>>,
    minimum: u32,
) -> bool {
    // Share one cost across all terms covered by the same upper bound.
    // Only number limits that actually participate in this proof.
    let mut slots = BTreeMap::new();
    let mut costs = Vec::new();
    let mut choices = Vec::new();
    for (literal, guard) in terms {
        let Some(bounds) = limits.get(literal) else {
            return false;
        };
        let mut options = Vec::new();
        for bound in bounds {
            if bound.max >= minimum || guard & !bound.guard != 0 {
                continue;
            }
            let slot = *slots.entry(bound.condition).or_insert_with(|| {
                costs.push((bound.max, 0usize));
                costs.len() - 1
            });
            costs[slot].1 += 1;
            options.push(slot);
        }
        if options.is_empty() {
            return false;
        }
        choices.push(options);
    }
    if costs.iter().any(|&(_, covered)| covered == choices.len()) {
        return true;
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

fn condition(
    segment: &str,
    negative: bool,
    pipeline: Transform,
) -> Result<Condition<'_>, RuleError> {
    let (segment, min, max) = if negative {
        if segment.contains(['{', '}']) {
            return Err(RuleError::InvalidCount);
        }
        (segment, 0, Some(0))
    } else {
        bounds(segment)?
    };
    let parse = |alternative| {
        let (literal, guard) = boundary::parse(alternative);
        Alternative::new(literal, guard, pipeline)
    };
    let alternatives = if segment.contains('|') {
        let mut alternatives = segment
            .split('|')
            .map(parse)
            .collect::<Result<Vec<_>, _>>()?;
        alternatives.sort_unstable_by(|a, b| a.literal.cmp(&b.literal));
        alternatives.dedup_by(|a, b| {
            if a.literal != b.literal {
                return false;
            }
            b.guard |= a.guard;
            true
        });
        Items::Many(alternatives.into_boxed_slice())
    } else {
        Items::One(parse(segment)?)
    };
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
