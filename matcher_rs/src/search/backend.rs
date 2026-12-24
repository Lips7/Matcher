use std::ops::{ControlFlow, Range};

use super::{Dfa, Hit, dense::General};

pub(crate) enum Backend {
    General(Box<General>),
    Dfa(Box<Dfa>),
}

impl Backend {
    pub(super) fn min_pattern_len(&self) -> usize {
        match self {
            Self::General(a) => a.min_pattern_len(),
            Self::Dfa(a) => a.min_pattern_len(),
        }
    }

    pub(super) fn max_pattern_len(&self) -> usize {
        match self {
            Self::General(a) => a.max_pattern_len(),
            Self::Dfa(a) => a.max_pattern_len(),
        }
    }

    pub(super) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::General(a) => a.find(text.as_bytes(), 0).is_some(),
            Self::Dfa(a) => a.find(text.as_bytes(), 0).is_some(),
        }
    }

    pub(super) fn find(&self, bytes: &[u8], start: usize) -> Option<Hit> {
        match self {
            Self::General(a) => a.find(bytes, start),
            Self::Dfa(a) => a.find(bytes, start),
        }
    }

    pub(super) fn occurrences<B>(
        &self,
        bytes: &[u8],
        start: usize,
        visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        match self {
            Self::General(a) => a.occurrences(bytes, start, visit),
            Self::Dfa(a) => a.occurrences(bytes, start, visit),
        }
    }
}
