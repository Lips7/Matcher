//! Exact overlapping word enumeration for the initial fixed plan.

use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use memchr::memmem::Finder;

pub(crate) enum Index {
    Literal(Finder<'static>),
    Automaton(AhoCorasick),
}

impl Index {
    pub(crate) fn build(literals: &[String]) -> Result<Self, aho_corasick::BuildError> {
        if let [literal] = literals {
            return Ok(Self::Literal(Finder::new(literal).into_owned()));
        }
        let index = AhoCorasickBuilder::new()
            .match_kind(MatchKind::Standard)
            .build(literals)?;
        Ok(Self::Automaton(index))
    }

    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Literal(finder) => finder.find(text.as_bytes()).is_some(),
            Self::Automaton(index) => index.is_match(text),
        }
    }

    #[inline]
    pub(crate) fn occurrences<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        match self {
            Self::Literal(finder) => {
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
        }
        ControlFlow::Continue(())
    }
}
