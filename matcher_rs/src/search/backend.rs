//! Own either the selected DFA or the general Aho-Corasick backend.
//! A direct DFA exposes transitions without retaining a second automaton.

use std::ops::{ControlFlow, Range};

use aho_corasick::{
    AhoCorasick, Input, Match,
    automaton::{Automaton, OverlappingState},
    dfa::DFA,
};

pub(crate) enum Backend {
    Ac(AhoCorasick),
    Dfa(Box<DFA>),
}

impl Backend {
    pub(super) fn memory_usage(&self) -> usize {
        match self {
            Self::Ac(a) => a.memory_usage(),
            Self::Dfa(a) => a.memory_usage() + size_of::<DFA>(),
        }
    }

    pub(super) fn min_pattern_len(&self) -> usize {
        match self {
            Self::Ac(a) => a.min_pattern_len(),
            Self::Dfa(a) => a.min_pattern_len(),
        }
    }

    pub(super) fn max_pattern_len(&self) -> usize {
        match self {
            Self::Ac(a) => a.max_pattern_len(),
            Self::Dfa(a) => a.max_pattern_len(),
        }
    }

    pub(super) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Ac(a) => a.is_match(text),
            Self::Dfa(a) => a
                .try_find(&Input::new(text).earliest(true))
                .expect("standard DFA")
                .is_some(),
        }
    }

    pub(super) fn find(&self, input: Input<'_>) -> Option<Match> {
        match self {
            Self::Ac(a) => a.find(input),
            Self::Dfa(a) => a.try_find(&input).expect("standard DFA"),
        }
    }

    pub(super) fn find_overlapping(&self, input: Input<'_>, state: &mut OverlappingState) {
        match self {
            Self::Ac(a) => a.find_overlapping(input, state),
            Self::Dfa(a) => a.try_find_overlapping(&input, state).expect("standard DFA"),
        }
    }

    pub(super) fn occurrences<B>(
        &self,
        input: Input<'_>,
        mut visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        match self {
            Self::Ac(a) => {
                for hit in a.find_overlapping_iter(input) {
                    visit(hit.pattern().as_usize(), hit.range())?;
                }
            }
            Self::Dfa(a) => {
                for hit in a.try_find_overlapping_iter(input).expect("standard DFA") {
                    visit(hit.pattern().as_usize(), hit.range())?;
                }
            }
        }
        ControlFlow::Continue(())
    }

    #[cfg(test)]
    pub(super) fn kind(&self) -> aho_corasick::AhoCorasickKind {
        match self {
            Self::Ac(a) => a.kind(),
            Self::Dfa(_) => aho_corasick::AhoCorasickKind::DFA,
        }
    }
}
