mod prefix;
mod split;

use prefix::PrefixIndex;
use split::SplitIndex;

use super::{Compiled, EvaluationPlan, ExistencePlan, RuleSpec, RuleStore};
use crate::{MatcherError, RuleId, RuleKind, search::Index, views::Transform};

pub(crate) enum PlainIndex {
    Split(Box<SplitIndex>),
    Prefix(Box<PrefixIndex>),
    Search {
        index: Box<Index>,
        ascii: Option<Box<Index>>,
        early: Option<Box<crate::search::EarlyIndex>>,
    },
}

impl PlainIndex {
    fn build(words: &mut [&str]) -> Result<(Self, usize), MatcherError> {
        if let Some(prefix) = PrefixIndex::build(words) {
            return Ok((Self::Prefix(prefix), 0));
        }
        // A split index and an auxiliary ASCII scanner need the same proof.
        // Check the sorted dictionary once, before any prefilter seed swap.
        let boundary = split::alphabet_boundary(words);
        if let Some(at) = boundary
            && let Some(split) = SplitIndex::build(words, at)
        {
            return Ok((Self::Split(split), 0));
        }
        let (index, seed) = Index::build_plain(words)?;
        let ascii = boundary.and_then(|at| index.ascii_lanes(&words[..at]));
        let early = crate::search::EarlyIndex::build(&index, words, seed);
        Ok((
            Self::Search {
                index: Box::new(index),
                ascii,
                early,
            },
            seed,
        ))
    }
}

pub(crate) struct Derived {
    pub(crate) terms: Box<[u32]>,
    pub(crate) positive: usize,
    pub(crate) next: u32,
}

pub(crate) struct PackedRules {
    pub(crate) derived: Vec<Derived>,
    pub(crate) heads: Vec<u32>,
    pub(crate) scan: PlainIndex,
    // The remainder always uses the general compiler, so nesting stops here.
    pub(crate) remainder: Option<crate::Matcher>,
    pub(crate) covered: bool,
    text: String,
    ids: Vec<RuleId>,
    pub(super) by_id: Box<[u32]>,
    literals: Vec<u64>,
    ends: Vec<u32>,
}

impl PackedRules {
    fn text_bytes(specs: &[RuleSpec<'_>]) -> Option<u32> {
        specs.iter().try_fold(0u32, |total, spec| {
            total.checked_add(u32::try_from(spec.text.len()).ok()?)
        })
    }

    fn new(
        specs: &mut [RuleSpec<'_>],
        bytes: u32,
        remainder: Option<crate::Matcher>,
        covered: bool,
        mut derived: Vec<Derived>,
    ) -> Result<Self, MatcherError> {
        let patterns = specs.len() - derived.len();
        let mut literals: Vec<_> = specs[..patterns].iter().map(|s| s.text.as_ref()).collect();
        let (scan, seed) = PlainIndex::build(&mut literals)?;
        // Match the scanner's pattern order in both storage and derived rules.
        if seed != 0 {
            specs.swap(0, seed);
            for term in derived.iter_mut().flat_map(|d| &mut d.terms) {
                if *term == 0 {
                    *term = seed as u32;
                } else if *term == seed as u32 {
                    *term = 0;
                }
            }
        }
        // Nominate each rule from its least shared positive term. Reuse
        // the frequency table as one-based posting heads.
        let mut heads = Vec::new();
        if !derived.is_empty() {
            heads.resize(patterns, 0u32);
            for rule in &derived {
                for &term in &rule.terms[..rule.positive] {
                    heads[term as usize] += 1;
                }
            }
            for rule in &mut derived {
                let anchor = (0..rule.positive)
                    .min_by_key(|&i| heads[rule.terms[i] as usize])
                    .unwrap();
                rule.terms.swap(0, anchor);
            }
            heads.fill(0);
            for (i, rule) in derived.iter_mut().enumerate() {
                rule.next = std::mem::replace(&mut heads[rule.terms[0] as usize], i as u32 + 1);
            }
        }
        let mut text = String::with_capacity(bytes as usize);
        let mut ids = Vec::with_capacity(
            specs.len() + remainder.as_ref().map_or(0, |m| m.compiled.rule_count()),
        );
        let mut literals = Vec::new();
        let mut ends = Vec::with_capacity(specs.len());
        for spec in specs {
            text.push_str(&spec.text);
            if spec.kind == RuleKind::Literal {
                let word = ids.len() / 64;
                literals.resize(word + 1, 0);
                literals[word] |= 1 << (ids.len() % 64);
            }
            ids.push(spec.id);
            ends.push(u32::try_from(text.len()).expect("checked packed length"));
        }
        // Only the first ends.len() IDs have a packed pattern. The suffix
        // addresses the general rules in their original ID order.
        if let Some(extra) = &remainder {
            ids.extend(
                extra
                    .compiled
                    .general_rules()
                    .iter()
                    .map(super::CompiledRule::id),
            );
        }
        // Packed pattern order differs from the public ID order.
        let mut by_id: Vec<_> = (0..ids.len()).map(|i| i as u32).collect();
        by_id.sort_unstable_by_key(|&i| ids[i as usize]);
        Ok(Self {
            scan,
            heads,
            derived,
            remainder,
            covered,
            by_id: by_id.into_boxed_slice(),
            text,
            ids,
            literals,
            ends,
        })
    }

    pub(crate) fn batch_dfa(&self) -> Option<crate::search::BatchDfa<'_>> {
        if self.remainder.is_some() || !self.derived.is_empty() {
            return None;
        }
        match &self.scan {
            PlainIndex::Prefix(_) => None,
            PlainIndex::Split(s) => s.joined.as_ref()?.batch_dfa(),
            PlainIndex::Search { index, .. } => index.batch_dfa(),
        }
    }

    pub(crate) fn is_match(&self, text: &str) -> bool {
        match &self.scan {
            PlainIndex::Split(s) => s.is_match(self, text),
            PlainIndex::Prefix(prefix) => prefix.first(self, text).is_some(),
            PlainIndex::Search { index, early, .. } => early
                .as_ref()
                .map_or_else(|| index.is_match(text), |i| i.any(index, text).is_some()),
        }
    }

    fn range(&self, id: usize) -> std::ops::Range<usize> {
        let start = if id == 0 { 0 } else { self.ends[id - 1] };
        start as usize..self.ends[id] as usize
    }

    pub(crate) fn len(&self) -> usize {
        self.ends.len() - self.derived.len()
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        let scan = match &self.scan {
            PlainIndex::Split(s) => s.heap_bytes(),
            PlainIndex::Prefix(prefix) => prefix.heap_bytes(),
            PlainIndex::Search {
                index,
                ascii,
                early,
            } => {
                size_of::<Index>()
                    + early.as_ref().map_or(0, |i| i.heap_bytes())
                    + index.heap_bytes()
                    + ascii
                        .as_ref()
                        .map_or(0, |i| size_of::<Index>() + i.heap_bytes())
            }
        };
        scan + self.heads.capacity() * size_of::<u32>()
            + self.derived.capacity() * size_of::<Derived>()
            + self
                .derived
                .iter()
                .map(|d| size_of_val(&*d.terms))
                .sum::<usize>()
            + self
                .remainder
                .as_ref()
                .map_or(0, |m| size_of::<Compiled>() + m.heap_bytes())
            + size_of_val(&*self.by_id)
            + self.text.capacity()
            + self.literals.capacity() * size_of::<u64>()
            + (self.ids.capacity() + self.ends.capacity()) * size_of::<u32>()
    }

    #[inline]
    pub(crate) fn id(&self, index: usize) -> RuleId {
        self.ids[index]
    }

    pub(super) fn index_of(&self, id: RuleId) -> Option<usize> {
        let at = self
            .by_id
            .binary_search_by_key(&id, |&i| self.id(i as usize))
            .ok()?;
        Some(self.by_id[at] as usize)
    }

    pub(super) fn rule(&self, index: usize) -> crate::Rule<'_> {
        if index >= self.ends.len() {
            return self
                .remainder
                .as_ref()
                .unwrap()
                .compiled
                .rule_at(index - self.ends.len());
        }
        let id = self.ids[index];
        crate::Rule {
            id,
            transform: Transform::NONE,
            kind: if self
                .literals
                .get(index / 64)
                .is_some_and(|word| word & (1 << (index % 64)) != 0)
            {
                RuleKind::Literal
            } else {
                RuleKind::Expression
            },
            text: &self.text[self.range(index)],
        }
    }
}

fn raw(spec: &RuleSpec<'_>) -> bool {
    spec.transform == Transform::NONE
        && !spec.text.is_empty()
        && (spec.kind == RuleKind::Literal || !crate::syntax::has_syntax(&spec.text))
}

// A proof starts at one of its positive terms. If every such term
// has a lower-ID literal, the literal wins even on an equal span.
fn covered_by(spec: &RuleSpec<'_>, sorted: &[RuleSpec<'_>]) -> bool {
    crate::syntax::parse(spec.kind, &spec.text, Transform::NONE).is_ok_and(|segments| {
        segments.iter().filter(|s| !s.negative).all(|s| {
            s.alternatives.iter().all(|a| {
                sorted
                    .binary_search_by(|p| p.text.as_ref().cmp(&a.literal))
                    .is_ok_and(|i| sorted[i].id < spec.id)
            })
        })
    })
}

// A literal's first range is enough for a single unguarded occurrence.
// Vetoes must also be present in the main index.
fn derive(spec: &RuleSpec<'_>, main: &[RuleSpec<'_>]) -> Option<Derived> {
    if spec.transform != Transform::NONE {
        return None;
    }
    let segments = crate::syntax::parse(spec.kind, &spec.text, Transform::NONE).ok()?;
    let mut terms = Vec::with_capacity(segments.len());
    let mut positive = 0;
    for segment in segments {
        let [term] = segment.alternatives.as_slice() else {
            return None;
        };
        if segment.threshold != 1 || term.guard != crate::syntax::UNCONDITIONAL {
            return None;
        }
        let index = main
            .binary_search_by(|p| p.text.as_ref().cmp(&term.literal))
            .ok()?;
        if !segment.negative {
            if main[index].id >= spec.id {
                return None;
            }
            positive += 1;
        }
        terms.push(index as u32);
    }
    Some(Derived {
        next: 0,
        terms: terms.into_boxed_slice(),
        positive,
    })
}

pub(super) fn try_build(specs: &mut Vec<RuleSpec<'_>>) -> Result<Option<Compiled>, MatcherError> {
    if specs.len() < 2 || specs.len() > u32::MAX as usize {
        return Ok(None);
    }
    // Small dictionaries already fit the general scanner. Above that
    // range, keep at least four main patterns per exception.
    let budget = if specs.len() >= 128 {
        specs.len() / 5
    } else {
        0
    };
    // Reject large mixed dictionaries without disturbing public ID order.
    let mut exceptions = Vec::new();
    for (i, spec) in specs.iter().enumerate() {
        if !raw(spec) {
            if exceptions.len() == budget {
                return Ok(None);
            }
            exceptions.push(i);
        }
    }
    let mut n = specs.len();
    for i in exceptions.into_iter().rev() {
        n -= 1;
        specs.swap(i, n);
    }
    specs[..n].sort_unstable_by(|a, b| a.text.cmp(&b.text).then_with(|| a.id.cmp(&b.id)));
    let mut unique = 1;
    for i in 1..n {
        if specs[unique - 1].text != specs[i].text {
            specs.swap(unique, i);
            unique += 1;
        }
    }
    let scan_budget = specs.len() / 512;
    let (main, extra) = specs.split_at_mut(unique);
    if extra.len() > budget {
        specs.sort_unstable_by_key(|s| s.id);
        return Ok(None);
    }
    // Keep derived metadata in posting order immediately after the main
    // patterns. Only the remaining suffix needs a separate scanner.
    let mut derived = Vec::new();
    for i in 0..extra.len() {
        if let Some(rule) = derive(&extra[i], main) {
            extra.swap(i, derived.len());
            derived.push(rule);
        }
    }
    let rest = &extra[derived.len()..];
    let normalize_only = rest.iter().all(|s| {
        s.transform == Transform::NORMALIZE
            && (s.kind == RuleKind::Literal || !crate::syntax::has_syntax(&s.text))
    });
    if (!normalize_only && rest.len() > scan_budget)
        || rest
            .iter()
            .any(|s| s.transform == Transform::NONE && !covered_by(s, main))
    {
        specs.sort_unstable_by_key(|s| s.id);
        return Ok(None);
    }
    let covered = !rest.is_empty() && rest.iter().all(|s| s.transform == Transform::NONE);
    let packed_len = unique + derived.len();
    let Some(bytes) = PackedRules::text_bytes(&specs[..packed_len]) else {
        specs.sort_unstable_by_key(|s| s.id);
        return Ok(None);
    };
    let remainder = if packed_len == specs.len() {
        None
    } else {
        let mut rules = specs.split_off(packed_len);
        rules.sort_unstable_by_key(|s| s.id);
        match Compiled::build_general(rules) {
            Ok(c) => Some(crate::Matcher { compiled: c.into() }),
            Err(MatcherError::InvalidRule { .. } | MatcherError::InvalidTransform { .. }) => None,
            Err(e) => return Err(e),
        }
    };
    let packed = PackedRules::new(specs, bytes, remainder, covered, derived)?;
    Ok(Some(Compiled {
        rules: RuleStore::Plain(packed),
        input: super::InputPlan::Separate,
        groups: Vec::new(),
        existence_plan: ExistencePlan::OriginalLiteral,
        has_shared_facts: false,
        evaluation_plan: EvaluationPlan::Literals,
        shared_prefixes: Default::default(),
    }))
}

#[cfg(test)]
#[path = "../../../tests/unit/compiler/plain.rs"]
mod tests;
