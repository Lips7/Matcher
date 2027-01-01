use std::ops::{ControlFlow, Range};

use memchr::memmem::Finder;

use crate::MatcherError;

mod backend;
mod batch;
mod dense;
mod double_array;
mod filter;
mod first;
mod impact;
mod lanes;
mod literal;
mod pair;
mod plan;
mod prefix;
mod quads;
mod simd;
mod split;
mod start;
mod window;
mod xor;
use backend::Backend;
pub(crate) use batch::{BatchAction, BatchDfa, RowEvidence};
pub(crate) use dense::Dfa;
use double_array::{Bytewise, Charwise};
pub(crate) use filter::{Filter, FoldedStarts};
pub(crate) use first::Hit;
pub(crate) use impact::Impact;
pub(crate) use lanes::{IdScan, MAX_OVERLAP_PATTERN, MIN_BLOCK_BYTES, MIN_EVIDENCE_BYTES};
pub(crate) use literal::NormalizeScan;
use literal::failure_links;
pub(crate) use prefix::{Patterns, PrefixIndex};
pub(crate) use quads::Quads;
pub(crate) use split::{SplitIndex, alphabet_boundary};
use start::Start;
pub(crate) use window::Windows;
pub(crate) use xor::Normalized;

pub(crate) enum Index {
    Literal {
        finder: Finder<'static>,
        prefix: Vec<usize>,
    },
    Automaton {
        index: Backend,
        start: Start,
        equal_width: bool,
        max_len: usize,
    },
    Prefix(Box<InStartOrder>),
    Charwise(Charwise),
    Bytewise(Bytewise),
}

pub(crate) enum PrefixPlan {
    Literal,
    Joint { stable: bool },
    Standalone { batch: bool },
}

pub(crate) struct InStartOrder {
    batch: Option<Box<Dfa>>,
    pub(crate) impact: Option<Box<impact::Impact>>,
    index: Box<PrefixIndex>,
    skip: Option<Box<pair::PairFilter>>,
    text: String,
    ends: Vec<u32>,
    max_len: usize,
}

impl InStartOrder {
    // Share this scanner across result contracts. A sparse pair mask
    // can rule out the entire input without probing the prefix tables.
    #[inline(never)]
    pub(crate) fn visit<B>(
        &self,
        text: &str,
        hit: &mut dyn FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut base = 0;
        if let Some(skip) = &self.skip {
            let Some(start) = skip.offset(text) else {
                return ControlFlow::Continue(());
            };
            base = start;
        }
        self.index.visit(self.patterns(), &text[base..], |id, r| {
            hit(id, base + r.start..base + r.end)
        })
    }

    fn patterns(&self) -> Patterns<'_> {
        Patterns {
            text: &self.text,
            ends: &self.ends,
        }
    }
}

pub(crate) struct DoubleArray<T, F = ()> {
    index: T,
    max_len: usize,
    start: F,
}

impl<T, F> DoubleArray<T, F> {
    fn new(index: T, literals: &[&str], start: F) -> Self {
        Self {
            index,
            max_len: literals.iter().map(|s| s.len()).max().unwrap_or(0),
            start,
        }
    }

    fn max_pattern_len(&self) -> usize {
        self.max_len
    }
}

impl Index {
    #[inline]
    fn dense_index(&self) -> Option<(&Dfa, &Start)> {
        match self {
            Self::Automaton {
                index: Backend::Dfa(dfa),
                start,
                ..
            } => Some((dfa, start)),
            _ => None,
        }
    }

    pub(crate) fn dfa(&self) -> Option<&Dfa> {
        self.dense_index().map(|(dfa, _)| dfa)
    }

    // Interleaved scans and external filters bypass the DFA candidate
    // search. Callers still decide how to honor the start constraint.
    #[inline]
    pub(crate) fn unfiltered_dfa(&self) -> Option<(&Dfa, &Start)> {
        self.dense_index().filter(|(dfa, _)| !dfa.filtered())
    }

    pub(crate) fn build(literals: &[&str], probe: bool) -> Result<Self, MatcherError> {
        Self::build_with(literals, probe, false, plan::select(literals))
    }

    // Prefix probes preserve end order for each individual spelling,
    // which suffices when different spellings cannot share a counter.
    pub(crate) fn independent_prefix(words: &[&str], plan: PrefixPlan) -> Option<Self> {
        let index = if matches!(plan, PrefixPlan::Joint { .. }) {
            PrefixIndex::build(words)?
        } else if matches!(plan, PrefixPlan::Literal) {
            impact::Impact::literal_backend()?;
            PrefixIndex::auxiliary(words)?
        } else {
            PrefixIndex::filtered(words)?
        };
        // PrefixIndex caps both cardinality and individual lengths.
        let mut text = String::with_capacity(words.iter().map(|s| s.len()).sum());
        let mut max_len = 0;
        let ends = words
            .iter()
            .map(|word| {
                text.push_str(word);
                max_len = max_len.max(word.len());
                text.len() as u32
            })
            .collect();
        let impact = if matches!(plan, PrefixPlan::Literal) {
            Some(impact::Impact::build(&text)?)
        } else if matches!(plan, PrefixPlan::Joint { stable: true }) {
            impact::Impact::build(&text)
        } else {
            None
        };
        // Only raw proof rows may use byte end offsets without projection.
        let batch = if matches!(plan, PrefixPlan::Standalone { batch: true }) {
            Dfa::with_budget(words, false, 1 << 20)
                .filter(|dfa| !dfa.filtered())
                .map(Box::new)
        } else {
            None
        };
        Some(Self::Prefix(Box::new(InStartOrder {
            batch,
            impact,
            skip: if index.filters_starts() {
                None
            } else {
                pair::PairFilter::build(words).filter(|filter| filter.selective())
            },
            index,
            text,
            ends,
            max_len,
        })))
    }

    // Keep lane scans available when two small expression dictionaries
    // combine into a compact transition table. Bound the extra storage.
    pub(crate) fn small_dense(words: &[&str]) -> Option<Self> {
        let dfa = Dfa::with_budget(words, false, 1 << 20)?;
        Some(Self::automaton(words, Backend::Dfa(Box::new(dfa))))
    }

    pub(crate) fn build_ascii_folded(literals: &[&str]) -> Result<Option<Self>, MatcherError> {
        if !plan::ascii_fold_eligible(literals) {
            return Ok(None);
        }
        plan::folded_plan(literals)
            .map(|plan| Self::build_with(literals, false, true, plan))
            .transpose()
    }

    fn build_with(
        literals: &[&str],
        probe: bool,
        ascii_folded: bool,
        plan: plan::Plan,
    ) -> Result<Self, MatcherError> {
        if let [literal] = literals {
            return Ok(Self::Literal {
                finder: Finder::new(literal).into_owned(),
                prefix: if probe {
                    failure_links(literal.as_bytes())
                } else {
                    Vec::new()
                },
            });
        }
        let selected = match plan {
            plan::Plan::Charwise(suffix) => Charwise::build(literals, suffix).map(Self::Charwise),
            plan::Plan::Bytewise => Bytewise::build(literals).map(Self::Bytewise),
            plan::Plan::Dfa(dfa) => Some(Self::automaton(literals, Backend::Dfa(dfa))),
            plan::Plan::Auto => None,
        };
        if let Some(index) = selected {
            return Ok(index);
        }
        let table = dense::General::build(literals, ascii_folded).ok_or_else(|| {
            MatcherError::AutomatonBuild {
                reason: "dictionary exceeds the transition table capacity".to_owned(),
            }
        })?;
        Ok(Self::automaton(literals, Backend::General(Box::new(table))))
    }

    // Optional indexes must fit the DFA budget and support interleaved
    // scans. A fallback automaton would duplicate the main index.
    pub(crate) fn lane_dfa(words: &[&str]) -> Option<Box<Self>> {
        let plan::Plan::Dfa(dfa) = plan::select(words) else {
            return None;
        };
        let index = Self::automaton(words, Backend::Dfa(dfa));
        index.unfiltered_dfa()?;
        Some(Box::new(index))
    }

    // A compact two-byte alphabet has many active prefixes. A witness
    // can stop in the scalar trie. For longer complete scans a bounded
    // DFA can process several independent byte lanes instead.
    fn two_byte_initials(words: &[&str]) -> bool {
        words.iter().all(|w| w.as_bytes()[0] & 0xe0 == 0xc0)
    }

    pub(crate) fn prefer_byte_scan(&self, words: &[&str]) -> bool {
        self.dfa().is_some()
            && self.max_pattern_len() <= MAX_OVERLAP_PATTERN
            && Self::two_byte_initials(words)
    }

    pub(crate) fn full_table(&self, words: &[&str]) -> Option<Box<Self>> {
        if !matches!(self, Self::Charwise(_)) || !Self::two_byte_initials(words) {
            return None;
        }
        let dense = Dfa::with_budget(words, false, plan::AUX_DFA_TRANSITION_BYTES)?;
        Some(Box::new(Self::automaton(
            words,
            Backend::Dfa(Box::new(dense)),
        )))
    }

    pub(crate) fn scalar_start(&self, text: &str) -> Option<usize> {
        match self {
            Self::Charwise(index) => index.scan_suffix(text).map(|(at, _)| at),
            _ => Some(0),
        }
    }

    pub(crate) fn ascii_lanes(&self, ascii: &[&str]) -> Option<Box<Self>> {
        if !matches!(self, Self::Charwise(i) if i.ascii_start())
            || ascii.iter().any(|s| s.len() > MAX_OVERLAP_PATTERN)
        {
            return None;
        }
        Self::lane_dfa(ascii)
    }

    fn automaton(literals: &[&str], index: Backend) -> Self {
        let max_len = index.max_pattern_len();
        Self::Automaton {
            equal_width: index.min_pattern_len() == max_len,
            index,
            start: Start::new(literals),
            max_len,
        }
    }

    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        self.any_pattern(text).is_some()
    }

    #[inline]
    pub(crate) fn first_pattern(&self, text: &str) -> Option<usize> {
        match self {
            Self::Literal { finder, .. } => finder.find(text.as_bytes()).map(|_| 0),
            Self::Automaton { index, start, .. } => {
                let start = start.offset(text)?;
                index.find(text.as_bytes(), start).map(|hit| hit.pattern)
            }
            Self::Prefix(p) => p.index.first(p.patterns(), text).map(|hit| hit.pattern),
            Self::Charwise(index) => index.first_pattern(text),
            Self::Bytewise(index) => index.first_pattern(text),
        }
    }

    pub(crate) fn max_pattern_len(&self) -> usize {
        match self {
            Self::Literal { finder, .. } => finder.needle().len(),
            Self::Automaton { max_len, .. } => *max_len,
            Self::Prefix(p) => p.max_len,
            Self::Charwise(index) => index.max_pattern_len(),
            Self::Bytewise(index) => index.max_pattern_len(),
        }
    }

    // Occurrences overlap. Ordinary indexes visit hits in nondecreasing
    // end order. Callers opting into independent_prefix get end order
    // within each spelling, since they need no ordering between spellings.
    #[inline]
    pub(crate) fn occurrences<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        match self {
            Self::Literal { finder, .. } => {
                let mut from = 0;
                while let Some(offset) = finder.find(&text.as_bytes()[from..]) {
                    let start = from + offset;
                    on_hit(0, start..start + finder.needle().len())?;
                    // The literal is nonempty, and advance by one byte to
                    // include overlapping occurrences.
                    from = start + 1;
                }
            }
            Self::Automaton { index, start, .. } => {
                let Some(start) = start.offset(text) else {
                    return ControlFlow::Continue(());
                };
                return index.occurrences(text.as_bytes(), start, |_| true, on_hit);
            }
            Self::Prefix(p) => return p.visit(text, &mut on_hit),
            Self::Charwise(index) => return index.occurrences(text, on_hit),
            Self::Bytewise(index) => return index.occurrences(text, on_hit),
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search.rs"]
mod tests;
