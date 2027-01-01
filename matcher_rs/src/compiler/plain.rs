use super::{Compiled, EvaluationPlan, ExistencePlan, RuleSpec, RuleStore};
use crate::search::{Patterns, PrefixIndex, SplitIndex, alphabet_boundary};
use crate::{MatcherError, RuleId, RuleKind, search::Index, views::Transform};

#[derive(Clone, Copy)]
pub(crate) enum WindowGoal {
    Any,
    First,
    All,
}

pub(crate) enum PlainIndex {
    Split(Box<SplitIndex>),
    Prefix(Box<PrefixIndex>),
    Small(Box<crate::search::Filter>),
    Search {
        index: Box<Index>,
        ascii: Option<Box<Index>>,
        full: Option<Box<Index>>,
    },
}

impl PlainIndex {
    fn build(words: &[&str], direct: bool) -> Result<Self, MatcherError> {
        if let Some(prefix) = PrefixIndex::build(words) {
            return Ok(Self::Prefix(prefix));
        }
        // A split index and an auxiliary ASCII scanner need the same proof.
        let boundary = alphabet_boundary(words);
        if let Some(at) = boundary
            && let Some(split) = SplitIndex::build(words, at)
        {
            return Ok(Self::Split(split));
        }
        let index = Index::build(words, false)?;
        let index = match crate::search::Filter::build(words, Box::new(index)) {
            Ok(filter) => return Ok(Self::Small(filter)),
            Err(index) => index,
        };
        let ascii = boundary.and_then(|at| index.ascii_lanes(&words[..at]));
        let full = if direct {
            index.full_table(words)
        } else {
            None
        };
        Ok(Self::Search { index, ascii, full })
    }
}

pub(crate) struct Derived {
    pub(crate) terms: Box<[u32]>,
    pub(crate) positive: usize,
    pub(crate) next: u32,
}

pub(crate) struct PackedRules {
    windows: Option<Box<crate::search::Windows>>,
    pub(crate) derived: Vec<Derived>,
    pub(crate) heads: Vec<u32>,
    pub(crate) scan: PlainIndex,
    // The remainder always uses the general compiler, so nesting stops here.
    pub(super) remainder: Option<Box<Compiled>>,
    pub(super) covered: bool,
    text: String,
    ids: Vec<RuleId>,
    by_id: Box<[u32]>,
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
        remainder: Option<Box<Compiled>>,
        covered: bool,
        mut derived: Vec<Derived>,
    ) -> Result<Self, MatcherError> {
        let patterns = specs.len() - derived.len();
        let literals: Vec<_> = specs[..patterns].iter().map(|s| s.text.as_ref()).collect();
        let mut scan = PlainIndex::build(&literals, derived.is_empty())?;
        let windows = if derived.is_empty() {
            match &scan {
                PlainIndex::Search { index, .. } if index.dfa().is_some() => {
                    crate::search::Windows::build(&literals, Some(index))
                }
                PlainIndex::Split(_) => crate::search::Windows::build(&literals, None),
                _ => None,
            }
            .map(Box::new)
        } else {
            None
        };
        // A split dictionary needs only one scanner spanning both alphabets.
        if windows.is_none()
            && let PlainIndex::Split(split) = &mut scan
        {
            split.joined = Index::lane_dfa(&literals);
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
        let mut ids =
            Vec::with_capacity(specs.len() + remainder.as_ref().map_or(0, |m| m.rule_count()));
        let mut literals = vec![0u64; specs.len().div_ceil(64)];
        let mut ends = Vec::with_capacity(specs.len());
        for spec in specs {
            text.push_str(&spec.text);
            if spec.kind == RuleKind::Literal {
                let word = ids.len() / 64;
                literals[word] |= 1 << (ids.len() % 64);
            }
            ids.push(spec.id);
            ends.push(u32::try_from(text.len()).expect("checked packed length"));
        }
        // Only the first ends.len() IDs have a packed pattern. The suffix
        // addresses the general rules in their original ID order.
        if let Some(extra) = &remainder {
            ids.extend(extra.general_rules().iter().map(super::CompiledRule::id));
        }
        Ok(Self {
            scan,
            heads,
            derived,
            remainder,
            covered,
            by_id: id_order(&ids),
            text,
            ids,
            literals,
            ends,
            windows,
        })
    }

    // A lower-ID main literal always wins over a covered proof.
    pub(crate) fn competing(&self) -> Option<&Compiled> {
        if self.covered {
            None
        } else {
            self.remainder.as_deref()
        }
    }

    pub(crate) fn remaining_after(&self, main_hit: bool) -> Option<&Compiled> {
        if main_hit {
            self.remainder.as_deref()
        } else {
            self.competing()
        }
    }

    #[inline(always)]
    pub(crate) fn windows(&self, text: &str, goal: WindowGoal) -> Option<&crate::search::Windows> {
        let windows = self.windows.as_deref()?;
        // Vector anchors can reject long runs even for a witness. A
        // scalar probe competes with independent DFA lanes instead.
        if let PlainIndex::Search { index, .. } = &self.scan {
            let long = text.len() >= crate::search::MIN_BLOCK_BYTES;
            if long && matches!(goal, WindowGoal::All) && !windows.vectorized() {
                return None;
            }
            if !index.prefer_windows(
                text,
                long && matches!(goal, WindowGoal::Any) && !windows.vectorized(),
            ) {
                return None;
            }
        }
        Some(windows)
    }

    // Probe the middle of each half so a sparse first or last row cannot
    // pick a scanner on its own. Look past any common prefix, leaving
    // the last pattern width for late matches. Early or frequent candidates
    // favor the DFA lanes. This choice never rules out a hit.
    #[inline(never)]
    pub(crate) fn exhaustive_batch_dfa(
        &self,
        texts: &[&str],
    ) -> Option<crate::search::BatchDfa<'_>> {
        let batch = self.batch_dfa()?;
        const SAMPLE: usize = 8;
        if texts.len() >= 2 * SAMPLE && self.vectorized() {
            let selective = |half: &[&str]| {
                let start = (half.len() - SAMPLE) / 2;
                half[start..start + SAMPLE]
                    .iter()
                    .filter(|s| (256..crate::search::MIN_BLOCK_BYTES).contains(&s.len()))
                    .take(2)
                    .any(|s| {
                        let bytes = &s.as_bytes()[..s.len() - crate::search::MAX_OVERLAP_PATTERN];
                        match &self.scan {
                            PlainIndex::Small(f) => f.clear_vector_blocks(bytes),
                            _ => self
                                .windows
                                .as_ref()
                                .is_some_and(|w| w.clear_vector_blocks(bytes)),
                        }
                    })
            };
            let (left, right) = texts.split_at(texts.len() / 2);
            if selective(left) && selective(right) {
                return None;
            }
        }
        Some(batch)
    }

    // Sample away from the edges. Each scanner still starts at byte zero,
    // even when the sample misses a crossing literal.
    pub(crate) fn prefer_rows(
        &self,
        texts: &[&str],
        witness: Option<&crate::search::BatchDfa<'_>>,
    ) -> bool {
        let prefer = |text| match &self.scan {
            PlainIndex::Small(_) => witness.is_some_and(|batch| batch.prefer_row(text)),
            _ => self.windows.as_ref().is_some_and(|w| w.prefer_row(text)),
        };
        let quarter = texts.len() / 4;
        prefer(texts[quarter]) && prefer(texts[texts.len() - 1 - quarter])
    }

    pub(crate) fn vectorized(&self) -> bool {
        matches!(self.scan, PlainIndex::Small(_))
            || self.windows.as_ref().is_some_and(|w| w.vectorized())
    }

    pub(crate) fn batch_dfa(&self) -> Option<crate::search::BatchDfa<'_>> {
        if self.remainder.is_some() || !self.derived.is_empty() {
            return None;
        }
        match &self.scan {
            PlainIndex::Prefix(_) => None,
            PlainIndex::Small(f) => f.index.batch_dfa(),
            PlainIndex::Split(s) => s.joined.as_ref()?.batch_dfa(),
            PlainIndex::Search { index, .. } => index.batch_dfa(),
        }
    }

    pub(crate) fn patterns(&self) -> Patterns<'_> {
        Patterns {
            text: &self.text,
            ends: &self.ends,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.ends.len() - self.derived.len()
    }

    #[inline]
    pub(crate) fn id(&self, index: usize) -> RuleId {
        self.ids[index]
    }

    pub(super) fn rule_count(&self) -> usize {
        self.ids.len()
    }

    #[cfg(any(feature = "serde", test))]
    pub(super) fn ordered_index(&self, i: usize) -> usize {
        self.by_id.get(i).map_or(i, |&n| n as usize)
    }

    pub(super) fn index_of(&self, id: RuleId) -> Option<usize> {
        if self.by_id.is_empty() {
            return self.ids.binary_search(&id).ok();
        }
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
            text: &self.text[self.patterns().range(index)],
        }
    }
}

fn literal(spec: &RuleSpec<'_>) -> bool {
    crate::syntax::is_literal(spec.kind, &spec.text)
}

enum Exception {
    Derived(Derived),
    Covered,
    Uncovered,
}

// Every positive alternative must have a lower-ID main literal to cover
// the proof. Derivation also needs exact, single-occurrence terms and
// every veto in the main index. Check both conditions in one traversal.
fn classify(spec: &RuleSpec<'_>, main: &[RuleSpec<'_>]) -> Exception {
    let mut segments = Vec::new();
    let mut parser = crate::syntax::Parser::default();
    if parser
        .parse(spec.kind, &spec.text, Transform::NONE, &mut segments)
        .is_err()
    {
        return Exception::Uncovered;
    };
    let mut terms = Vec::with_capacity(segments.len());
    let mut positive = 0;
    let mut derivable = true;
    for segment in segments {
        derivable &= segment.threshold == 1 && segment.alternatives.len() == 1;
        for term in &*segment.alternatives {
            let index = main.binary_search_by(|p| p.text.as_ref().cmp(&term.literal));
            if !segment.negative {
                if !index.is_ok_and(|i| main[i].id < spec.id) {
                    return Exception::Uncovered;
                }
                positive += 1;
            }
            if let Ok(index) = index
                && term.guard == crate::syntax::UNCONDITIONAL
            {
                terms.push(index as u32);
            } else {
                derivable = false;
            }
        }
    }
    if !derivable {
        return Exception::Covered;
    }
    Exception::Derived(Derived {
        next: 0,
        terms: terms.into_boxed_slice(),
        positive,
    })
}

// Packed IDs are unique but follow scanner order. Invert a contiguous
// range directly, including ranges that start at a nonzero ID.
fn id_order(ids: &[u32]) -> Box<[u32]> {
    if ids.is_sorted() {
        return Box::default();
    }
    let mut order: Box<[_]> = (0..ids.len() as u32).collect();
    let lo = *ids.iter().min().unwrap();
    let hi = *ids.iter().max().unwrap();
    if (hi - lo) as usize == ids.len() - 1 {
        for (i, &id) in ids.iter().enumerate() {
            order[(id - lo) as usize] = i as u32;
        }
    } else {
        order.sort_unstable_by_key(|&i| ids[i as usize]);
    }
    order
}

// Keep the lowest ID for each pattern and move duplicates to the suffix.
fn unique_patterns(specs: &mut [RuleSpec<'_>]) -> usize {
    if specs.is_sorted_by(|a, b| a.text < b.text) {
        return specs.len();
    }
    specs.sort_unstable_by(|a, b| a.text.cmp(&b.text).then_with(|| a.id.cmp(&b.id)));
    let mut unique = 1;
    for i in 1..specs.len() {
        if specs[unique - 1].text != specs[i].text {
            specs.swap(unique, i);
            unique += 1;
        }
    }
    unique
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
        if spec.transform != Transform::NONE || spec.text.is_empty() || !literal(spec) {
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
    let unique = unique_patterns(&mut specs[..n]);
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
        if extra[i].transform != Transform::NONE {
            continue;
        }
        match classify(&extra[i], main) {
            Exception::Derived(rule) => {
                extra.swap(i, derived.len());
                derived.push(rule);
            }
            Exception::Covered => {}
            Exception::Uncovered => {
                specs.sort_unstable_by_key(|s| s.id);
                return Ok(None);
            }
        }
    }
    let rest = &extra[derived.len()..];
    if rest.len() > scan_budget
        && !rest
            .iter()
            .all(|s| s.transform == Transform::NORMALIZE && literal(s))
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
            Ok(c) => Some(Box::new(c)),
            Err(MatcherError::InvalidRule { .. } | MatcherError::InvalidTransform { .. }) => None,
            Err(e) => return Err(e),
        }
    };
    let packed = PackedRules::new(specs, bytes, remainder, covered, derived)?;
    Ok(Some(Compiled {
        rules: RuleStore::Plain(packed),
        starts: None,
        input: super::InputPlan::Separate,
        facts: Default::default(),
        groups: Vec::new(),
        existence_plan: ExistencePlan::OriginalLiteral,
        evaluation_plan: EvaluationPlan::Literals,
        shared_prefixes: Default::default(),
    }))
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/plain.rs"]
mod tests;
