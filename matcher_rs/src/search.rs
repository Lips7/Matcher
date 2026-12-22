use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasickBuilder, Input, MatchKind, dfa::DFA};
use memchr::memmem::Finder;

use crate::MatcherError;

mod backend;
mod bytewise;
mod charwise;
mod first;
mod inter;
mod lanes;
mod normalize;
mod pair;
mod plan;
mod probe;
mod start;
use backend::Backend;
use bytewise::Bytewise;
use charwise::Charwise;
pub(crate) use inter::BatchDfa;
pub(crate) use lanes::{MIN_BLOCK_BYTES, PlainBlocks};
pub(crate) use normalize::NormalizeScan;
use probe::failure_links;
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
        Ok((Self::build_with(literals, false, false, plan)?, seed))
    }

    pub(crate) fn build_ascii_folded(literals: &[&str]) -> Result<Option<Self>, MatcherError> {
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
        if let plan::Plan::Charwise(suffix) = plan
            && let Some(index) = Charwise::build(literals, suffix)
        {
            return Ok(Self::Charwise(index));
        }
        if plan == plan::Plan::Bytewise
            && let Some(index) = Bytewise::build(literals)
        {
            return Ok(Self::Bytewise(index));
        }
        if plan == plan::Plan::Dfa
            && let Some(index) = Self::direct_dfa(literals, ascii_folded)
        {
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
mod tests {
    use aho_corasick::AhoCorasick;

    use super::*;

    #[test]
    fn large_unicode_dictionary_prefix_filter_preserves_presence() {
        let literals = (0..1_024)
            .map(|id| format!("字-{id:06}!"))
            .collect::<Vec<_>>();
        let words = literals.iter().map(String::as_str).collect::<Vec<_>>();
        let index = Index::build(&words, false).unwrap();
        let Index::Automaton { start, .. } = &index else {
            panic!("large dictionaries use the automaton backend");
        };
        assert!(matches!(start, Start::Shared(_)));

        let threshold_hit = format!("字-000000!{}", "x".repeat(8_192 - "字-000000!".len()));
        let late_hit = format!("{}字-001023!", "前置中文 ".repeat(1_024));
        let long_miss = "中文无关内容 ".repeat(2_048);
        for (text, expected) in [
            ("字-000000!".to_owned(), true),
            (threshold_hit, true),
            (format!("{}字-001023!", "前置中文 ".repeat(64)), true),
            (late_hit, true),
            ("字-009999! 无关 字-000001!".to_owned(), true),
            ("中文无关内容 ".repeat(64), false),
            (long_miss, false),
            ("中".to_owned(), false),
        ] {
            assert_eq!(index.is_match(&text), expected, "{text:?}");
            assert_eq!(
                words.iter().any(|word| text.contains(*word)),
                expected,
                "reference for {text:?}"
            );
        }

        let text = format!("{}字-000001!", "字-009999! 无关 ".repeat(512));
        let expected_start = text.rfind("字-000001!").unwrap();
        let mut hits = Vec::new();
        let _: ControlFlow<()> = index.occurrences(&text, |pattern, range| {
            hits.push((pattern, range));
            ControlFlow::Continue(())
        });
        assert!(hits.contains(&(1, expected_start..expected_start + "字-000001!".len())));
    }

    #[test]
    fn unicode_prefix_gate_preserves_character_boundaries_and_size_threshold() {
        let small = Index::build(&["字-a", "字-b"], false).unwrap();
        let Index::Automaton { start, .. } = small else {
            panic!("multiple literals use the automaton backend");
        };
        assert!(matches!(start, Start::NonAscii));
    }

    #[test]
    fn non_ascii_start_skips_only_impossible_prefixes() {
        let words: Vec<_> = (0..128)
            .map(|i| format!("{}词语", char::from_u32(0x4e00 + i * 5).unwrap()))
            .collect();
        for count in [32, 128] {
            let literals: Vec<_> = words[..count].iter().map(String::as_str).collect();
            let index = Index::build(&literals, false).unwrap();
            let Index::Automaton { start, .. } = &index else {
                panic!("expected the byte automaton");
            };
            assert!(matches!(start, Start::NonAscii));
            let reference = AhoCorasick::new(&literals).unwrap();
            let mut texts = vec![
                String::new(),
                "x".repeat(8),
                "x".repeat(48),
                "x".repeat(65_536),
                format!("{} trailing", words[0]),
                "无关文字".repeat(1_024),
            ];
            for offset in [63, 64, 65, 4_096] {
                texts.push(format!("{}{}🙂{}", "x".repeat(offset), words[0], words[1]));
            }
            for text in texts {
                assert_eq!(index.is_match(&text), reference.is_match(&text));
                assert_eq!(
                    index.first_pattern(&text),
                    reference.find(&text).map(|hit| hit.pattern().as_usize())
                );
                let mut actual = Vec::new();
                let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
                    actual.push((id, range));
                    ControlFlow::Continue(())
                });
                let expected: Vec<_> = reference
                    .find_overlapping_iter(&text)
                    .map(|hit| (hit.pattern().as_usize(), hit.range()))
                    .collect();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn ascii_start_keeps_possible_matches_before_unicode() {
        let words: Vec<_> = (0..1_024).map(|i| format!("ab中-{i:06}!")).collect();
        let literals: Vec<_> = words.iter().map(String::as_str).collect();
        let index = Index::build(&literals, false).unwrap();
        let Index::Automaton { start, .. } = &index else {
            panic!("expected the byte automaton");
        };
        assert!(matches!(start, Start::Shared(_)));
        for offset in [0, 63, 64, 65, 8_192] {
            let text = format!("{}{}", "x".repeat(offset), words[0]);
            assert!(index.is_match(&text));
            assert_eq!(index.first_pattern(&text), Some(0));
            let mut hits = Vec::new();
            let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
                hits.push((id, range));
                ControlFlow::Continue(())
            });
            assert_eq!(hits, [(0, offset..offset + words[0].len())]);
        }

        let mixed = Index::build(&["字-a", "ascii-start"], false).unwrap();
        let Index::Automaton { start, .. } = &mixed else {
            panic!("expected the byte automaton");
        };
        assert!(matches!(start, Start::Any));
        assert!(mixed.is_match("ascii-start"));
        assert_eq!(mixed.first_pattern("ascii-start"), Some(1));
    }
}
