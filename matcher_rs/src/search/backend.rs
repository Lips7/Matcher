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
        fresh: impl FnMut(usize) -> bool,
        visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        match self {
            Self::General(a) => a.occurrences(bytes, start, fresh, visit),
            Self::Dfa(a) => a.occurrences(bytes, start, fresh, visit),
        }
    }
}
