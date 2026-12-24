use std::ops::{ControlFlow, Range};

use super::{Dfa, Hit};
use aho_corasick::{AhoCorasick, Input};

pub(crate) enum Backend {
    Ac(AhoCorasick),
    Dfa(Box<Dfa>),
}

impl Backend {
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
            Self::Dfa(a) => a.find(text.as_bytes(), 0).is_some(),
        }
    }

    pub(super) fn find(&self, bytes: &[u8], start: usize) -> Option<Hit> {
        match self {
            Self::Ac(a) => a
                .find(Input::new(bytes).range(start..))
                .map(|m| Hit::new(m.start(), m.end(), m.pattern().as_usize())),
            Self::Dfa(a) => a.find(bytes, start),
        }
    }

    pub(super) fn occurrences<B>(
        &self,
        bytes: &[u8],
        start: usize,
        mut visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        match self {
            Self::Ac(a) => {
                for hit in a.find_overlapping_iter(Input::new(bytes).range(start..)) {
                    visit(hit.pattern().as_usize(), hit.range())?;
                }
            }
            Self::Dfa(a) => return a.occurrences(bytes, start, visit),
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
