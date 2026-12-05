//! Exact overlapping word enumeration for the initial fixed plan.

use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};
use memchr::memmem::Finder;

use crate::views::ProcessType;

pub(crate) enum Index {
    Literal {
        finder: Finder<'static>,
        prefix: Vec<usize>,
    },
    Automaton(AhoCorasick),
}

impl Index {
    pub(crate) fn build(
        literals: &[String],
        probe: bool,
    ) -> Result<Self, aho_corasick::BuildError> {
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
        let index = AhoCorasickBuilder::new()
            .match_kind(MatchKind::Standard)
            .build(literals)?;
        Ok(Self::Automaton(index))
    }

    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Literal { finder, .. } => finder.find(text.as_bytes()).is_some(),
            Self::Automaton(index) => index.is_match(text),
        }
    }

    /// For one literal and one transform, probe for an early proof without
    /// allocating the view. If the prefix cannot prove a match, use the exact
    /// materialized path for the full input, including across the probe edge.
    pub(crate) fn is_match_in_view(&self, pipeline: ProcessType, text: &str) -> bool {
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
