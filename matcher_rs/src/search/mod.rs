use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasickBuilder, Input, MatchKind, dfa::DFA};
use memchr::memmem::Finder;

use crate::MatcherError;

mod backend;
mod batch;
mod double_array;
mod first;
mod lanes;
mod literal;
mod pair;
mod plan;
mod prefix;
mod split;
mod start;
use backend::Backend;
pub(crate) use batch::BatchDfa;
use double_array::{Bytewise, Charwise};
pub(crate) use first::EarlyIndex;
pub(crate) use lanes::{MIN_BLOCK_BYTES, PlainBlocks};
pub(crate) use literal::NormalizeScan;
use literal::failure_links;
pub(crate) use prefix::{Patterns, PrefixIndex};
pub(crate) use split::{SplitIndex, alphabet_boundary};
use start::Start;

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
    Charwise(Charwise),
    Bytewise(Bytewise),
}

pub(crate) struct DoubleArray<T, F = ()> {
    index: T,
    equal_width: bool,
    max_len: usize,
    stream_dense: bool,
    start: F,
    covered: Box<[u64]>,
}

impl<T, F> DoubleArray<T, F> {
    fn new(index: T, literals: &[&str], start: F) -> Self {
        Self {
            index,
            equal_width: literals.iter().all(|s| s.len() == literals[0].len()),
            max_len: literals.iter().map(|s| s.len()).max().unwrap_or(0),
            stream_dense: false,
            start,
            covered: Box::default(),
        }
    }

    fn equal_width(&self) -> bool {
        self.equal_width
    }

    fn max_pattern_len(&self) -> usize {
        self.max_len
    }
}

impl Index {
    pub(crate) fn dfa(&self) -> Option<&DFA> {
        match self {
            Self::Automaton {
                index: Backend::Dfa(dfa),
                ..
            } => Some(dfa),
            _ => None,
        }
    }

    #[cfg(feature = "instrumentation")]
    pub(crate) fn scanner(&self) -> &'static str {
        match self {
            Self::Literal { .. } => "literal",
            Self::Automaton {
                index: Backend::Dfa(_),
                ..
            } => "dfa",
            Self::Automaton {
                index: Backend::Ac(a),
                ..
            } => match a.kind() {
                aho_corasick::AhoCorasickKind::DFA => "ac-dfa",
                aho_corasick::AhoCorasickKind::ContiguousNFA => "contiguous-nfa",
                _ => "noncontiguous-nfa",
            },
            Self::Charwise(_) => "charwise",
            Self::Bytewise(_) => "bytewise",
        }
    }
    pub(crate) fn build(literals: &[&str], probe: bool) -> Result<Self, MatcherError> {
        Self::build_with(literals, probe, false, plan::select(literals))
    }

    // Select on sorted literals, then seed the DFA's greedy byte prefilter
    // with a long pattern. A short first word can bias it toward a common
    // interior byte and force frequent rescans. Return the swap so packed
    // results and the scanner use exactly the same pattern IDs.
    pub(crate) fn build_plain(literals: &mut [&str]) -> Result<(Self, usize), MatcherError> {
        let plan = plan::select(literals);
        let seed = if plan == plan::Plan::Dfa
            && literals.len() > plan::SMALL_DICTIONARY
            && literals.iter().all(|word| word.is_ascii())
        {
            literals
                .iter()
                .enumerate()
                .max_by_key(|(_, word)| word.len())
                .filter(|(_, word)| word.len() > literals[0].len())
                .map_or(0, |(id, _)| id)
        } else {
            0
        };
        literals.swap(0, seed);
        let mut index = Self::build_with(literals, false, false, plan)?;
        index.prepare_first(literals);
        Ok((index, seed))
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
            plan::Plan::Dfa => Self::direct_dfa(literals, ascii_folded),
            plan::Plan::Auto => None,
        };
        if let Some(index) = selected {
            return Ok(index);
        }
        let ac = AhoCorasickBuilder::new()
            .match_kind(MatchKind::Standard)
            .ascii_case_insensitive(ascii_folded)
            .build(literals)
            .map_err(|error| MatcherError::AutomatonBuild {
                reason: error.to_string(),
            })?;
        Ok(Self::automaton(literals, Backend::Ac(ac)))
    }

    // Optional indexes must fit the DFA budget and support interleaved
    // scans. A fallback automaton would duplicate the main index.
    pub(crate) fn lane_dfa(words: &[&str]) -> Option<Box<Self>> {
        if plan::select(words) != plan::Plan::Dfa {
            return None;
        }
        let index = Self::direct_dfa(words, false)?;
        index.batch_dfa()?;
        Some(Box::new(index))
    }

    pub(crate) fn ascii_lanes(&self, ascii: &[&str]) -> Option<Box<Self>> {
        if !matches!(self, Self::Charwise(i) if i.ascii_start())
            || ascii.iter().any(|s| s.len() > lanes::MAX_OVERLAP_PATTERN)
        {
            return None;
        }
        Self::lane_dfa(ascii)
    }

    fn direct_dfa(literals: &[&str], ascii_folded: bool) -> Option<Self> {
        let dfa = DFA::builder()
            .match_kind(MatchKind::Standard)
            .ascii_case_insensitive(ascii_folded)
            .build(literals)
            .ok()?;
        Some(Self::automaton(literals, Backend::Dfa(Box::new(dfa))))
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

    #[cfg(feature = "diagnostics")]
    pub(crate) fn heap_bytes(&self) -> usize {
        match self {
            Self::Literal { finder, prefix } => {
                finder.needle().len() + prefix.capacity() * size_of::<usize>()
            }
            Self::Automaton { index, start, .. } => index.memory_usage() + start.heap_bytes(),
            Self::Charwise(index) => index.heap_bytes() + size_of_val(&*index.covered),
            Self::Bytewise(index) => index.heap_bytes() + size_of_val(&*index.covered),
        }
    }

    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        observe!(ExistenceCalls);
        if text.len() >= MIN_BLOCK_BYTES && self.dfa().is_some() {
            return self.any_pattern(text).is_some();
        }
        observe!(ProbeInputBytes, text.len());
        match self {
            Self::Literal { finder, .. } => finder.find(text.as_bytes()).is_some(),
            Self::Automaton { index, start, .. } => {
                let Some(start) = start.offset(text) else {
                    return false;
                };
                index.is_match(text.get(start..).unwrap_or(text))
            }
            Self::Charwise(index) => index.is_match(text),
            Self::Bytewise(index) => index.is_match(text),
        }
    }

    #[inline]
    pub(crate) fn first_pattern(&self, text: &str) -> Option<usize> {
        observe!(FirstPatternCalls);
        observe!(ProbeInputBytes, text.len());
        match self {
            Self::Literal { finder, .. } => finder.find(text.as_bytes()).map(|_| 0),
            Self::Automaton { index, start, .. } => {
                let start = start.offset(text)?;
                index
                    .find(Input::new(text).range(start..))
                    .map(|hit| hit.pattern().as_usize())
            }
            Self::Charwise(index) => index.first_pattern(text),
            Self::Bytewise(index) => index.first_pattern(text),
        }
    }

    pub(crate) fn equal_width_automaton(&self) -> bool {
        match self {
            Self::Automaton { equal_width, .. } => *equal_width,
            Self::Charwise(index) => index.equal_width(),
            Self::Bytewise(index) => index.equal_width(),
            Self::Literal { .. } => false,
        }
    }

    pub(crate) fn max_pattern_len(&self) -> usize {
        match self {
            Self::Literal { finder, .. } => finder.needle().len(),
            Self::Automaton { max_len, .. } => *max_len,
            Self::Charwise(index) => index.max_pattern_len(),
            Self::Bytewise(index) => index.max_pattern_len(),
        }
    }

    // Visits overlapping hits in nondecreasing end-byte order. Hits with
    // the same end may have different starts. Callers may stop the scan.
    #[inline]
    pub(crate) fn occurrences<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        observe!(OverlapCalls);
        observe!(OverlapInputBytes, text.len());
        #[cfg(feature = "instrumentation")]
        let mut on_hit = |id, span: Range<usize>| {
            observe!(OverlapHits);
            let end = span.end;
            let flow = on_hit(id, span);
            if flow.is_break() {
                observe!(VisitorStops);
                observe!(StopEndBytes, end);
            }
            flow
        };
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
                let input = Input::new(text).range(start..);
                return index.occurrences(input, on_hit);
            }
            Self::Charwise(index) => return index.occurrences(text, on_hit),
            Self::Bytewise(index) => return index.occurrences(text, on_hit),
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search.rs"]
mod tests;
