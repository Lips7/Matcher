//! Exact word enumeration for compiled search indexes.

use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use memchr::memmem::Finder;

use crate::{syntax::BuildError, views::ProcessType};

/// Physical index choice for benchmark comparisons.
#[derive(Clone, Copy, Default)]
pub enum SearchBackend {
    #[default]
    Auto,
    #[cfg(feature = "_bench")]
    Nfa,
    #[cfg(feature = "_bench")]
    Dfa,
    #[cfg(feature = "_bench")]
    ByteDaac,
    #[cfg(feature = "_bench")]
    CharDaac,
}

pub(crate) enum Index {
    Literal {
        finder: Finder<'static>,
        prefix: Vec<usize>,
    },
    Automaton(AhoCorasick),
    #[cfg(feature = "_bench")]
    ByteDaac(daachorse::DoubleArrayAhoCorasick<usize>),
    #[cfg(feature = "_bench")]
    CharDaac(daachorse::CharwiseDoubleArrayAhoCorasick<usize>),
}

impl Index {
    pub(crate) fn build(
        literals: &[&str],
        probe: bool,
        backend: SearchBackend,
    ) -> Result<Self, BuildError> {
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
        #[cfg(feature = "_bench")]
        {
            let patterns = || literals.iter().enumerate().map(|(id, word)| (word, id));
            match backend {
                SearchBackend::ByteDaac => {
                    return daachorse::DoubleArrayAhoCorasickBuilder::new()
                        .match_kind(daachorse::MatchKind::Standard)
                        .build_with_values(patterns())
                        .map(Self::ByteDaac)
                        .map_err(BuildError::ExperimentalIndex);
                }
                SearchBackend::CharDaac => {
                    return daachorse::CharwiseDoubleArrayAhoCorasickBuilder::new()
                        .match_kind(daachorse::MatchKind::Standard)
                        .build_with_values(patterns())
                        .map(Self::CharDaac)
                        .map_err(BuildError::ExperimentalIndex);
                }
                _ => {}
            }
        }
        let kind = match backend {
            SearchBackend::Auto => None,
            #[cfg(feature = "_bench")]
            SearchBackend::Nfa => Some(aho_corasick::AhoCorasickKind::ContiguousNFA),
            #[cfg(feature = "_bench")]
            SearchBackend::Dfa => Some(aho_corasick::AhoCorasickKind::DFA),
            #[cfg(feature = "_bench")]
            SearchBackend::ByteDaac | SearchBackend::CharDaac => unreachable!(),
        };
        AhoCorasickBuilder::new()
            .match_kind(MatchKind::Standard)
            .kind(kind)
            .build(literals)
            .map(Self::Automaton)
            .map_err(BuildError::SearchIndex)
    }

    #[cfg(feature = "_bench")]
    pub(crate) fn heap_bytes(&self) -> usize {
        match self {
            Self::Literal { finder, prefix } => {
                finder.needle().len() + prefix.capacity() * size_of::<usize>()
            }
            Self::Automaton(index) => index.memory_usage(),
            Self::ByteDaac(index) => index.heap_bytes(),
            Self::CharDaac(index) => index.heap_bytes(),
        }
    }

    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Literal { finder, .. } => finder.find(text.as_bytes()).is_some(),
            Self::Automaton(index) => index.is_match(text),
            #[cfg(feature = "_bench")]
            Self::ByteDaac(index) => index.find_iter(text.as_bytes()).next().is_some(),
            #[cfg(feature = "_bench")]
            Self::CharDaac(index) => index.find_iter(text).next().is_some(),
        }
    }

    pub(crate) fn first_literal(&self, text: &str) -> Option<Range<usize>> {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the plan requires a single-literal index");
        };
        let start = finder.find(text.as_bytes())?;
        Some(start..start + finder.needle().len())
    }

    /// For one literal and one transform, probe for an early proof without
    /// allocating the view. If the prefix cannot prove a match, use the exact
    /// materialized path for the full input, including across the probe edge.
    pub(crate) fn is_match_in_view(&self, pipeline: ProcessType, text: &str) -> bool {
        self.is_match_in_view_filtered(pipeline, text, None)
    }

    /// Delete only removes bytes, so a missing needle byte rules out a match.
    /// Apply this after the cheap transformed-prefix proof to skip a full
    /// projection on obvious misses.
    pub(crate) fn is_match_in_delete_view(&self, text: &str) -> bool {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the delete prefilter requires a single-literal index");
        };
        let required = *finder
            .needle()
            .last()
            .expect("indexed literals are nonempty");
        self.is_match_in_view_filtered(ProcessType::DELETE, text, Some(required))
    }

    fn is_match_in_view_filtered(
        &self,
        pipeline: ProcessType,
        text: &str,
        required_byte: Option<u8>,
    ) -> bool {
        const PROBE_BYTES: usize = 64;
        if pipeline == ProcessType::NONE {
            return self.is_match(text);
        }
        if text.len() > PROBE_BYTES
            && let Self::Literal { finder, prefix } = self
            && !prefix.is_empty()
        {
            let needle = finder.needle();
            let mut matched = 0;
            if pipeline.probe_prefix(text, PROBE_BYTES, |bytes| {
                for &byte in bytes {
                    while matched > 0 && needle[matched] != byte {
                        matched = prefix[matched - 1];
                    }
                    if needle[matched] == byte {
                        matched += 1;
                        if matched == needle.len() {
                            return true;
                        }
                    }
                }
                false
            }) {
                return true;
            }
        }
        if text.len() > PROBE_BYTES
            && required_byte.is_some_and(|byte| memchr::memchr(byte, text.as_bytes()).is_none())
        {
            return false;
        }
        self.is_match(&pipeline.apply(text))
    }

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
            Self::Automaton(index) => {
                for hit in index.find_overlapping_iter(text) {
                    on_hit(hit.pattern().as_usize(), hit.range())?;
                }
            }
            #[cfg(feature = "_bench")]
            Self::ByteDaac(index) => {
                for hit in index.find_overlapping_iter(text.as_bytes()) {
                    on_hit(hit.value(), hit.start()..hit.end())?;
                }
            }
            #[cfg(feature = "_bench")]
            Self::CharDaac(index) => {
                for hit in index.find_overlapping_iter(text) {
                    on_hit(hit.value(), hit.start()..hit.end())?;
                }
            }
        }
        ControlFlow::Continue(())
    }
}

fn failure_links(needle: &[u8]) -> Vec<usize> {
    let mut links = vec![0; needle.len()];
    let mut matched = 0;
    for (i, &byte) in needle.iter().enumerate().skip(1) {
        while matched > 0 && needle[matched] != byte {
            matched = links[matched - 1];
        }
        if needle[matched] == byte {
            matched += 1;
        }
        links[i] = matched;
    }
    links
}
