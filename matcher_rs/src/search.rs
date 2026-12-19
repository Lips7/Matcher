//! Exact word enumeration for compiled search indexes.

use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, Input, MatchKind};
use memchr::memmem::Finder;

use crate::{MatcherError, views::ProcessType};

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
    Automaton {
        index: AhoCorasick,
        cjk_prefix: Option<Finder<'static>>,
    },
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
        allow_cjk_prefix: bool,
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
        #[cfg(feature = "_bench")]
        {
            let patterns = || literals.iter().enumerate().map(|(id, word)| (word, id));
            match backend {
                SearchBackend::ByteDaac => {
                    return daachorse::DoubleArrayAhoCorasickBuilder::new()
                        .match_kind(daachorse::MatchKind::Standard)
                        .build_with_values(patterns())
                        .map(Self::ByteDaac)
                        .map_err(|error| MatcherError::AutomatonBuild {
                            reason: error.to_string(),
                        });
                }
                SearchBackend::CharDaac => {
                    return daachorse::CharwiseDoubleArrayAhoCorasickBuilder::new()
                        .match_kind(daachorse::MatchKind::Standard)
                        .build_with_values(patterns())
                        .map(Self::CharDaac)
                        .map_err(|error| MatcherError::AutomatonBuild {
                            reason: error.to_string(),
                        });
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
        let cjk_prefix =
            (allow_cjk_prefix && matches!(backend, SearchBackend::Auto) && literals.len() >= 1_024)
                .then(|| shared_unicode_prefix(literals))
                .flatten();
        let index = AhoCorasickBuilder::new()
            .match_kind(MatchKind::Standard)
            .kind(kind)
            .build(literals)
            .map_err(|error| MatcherError::AutomatonBuild {
                reason: error.to_string(),
            })?;
        Ok(Self::Automaton { index, cjk_prefix })
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        match self {
            Self::Literal { finder, prefix } => {
                finder.needle().len() + prefix.capacity() * size_of::<usize>()
            }
            Self::Automaton { index, cjk_prefix } => {
                index.memory_usage()
                    + cjk_prefix
                        .as_ref()
                        .map_or(0, |finder| finder.needle().len())
            }
            #[cfg(feature = "_bench")]
            Self::ByteDaac(index) => index.heap_bytes(),
            #[cfg(feature = "_bench")]
            Self::CharDaac(index) => index.heap_bytes(),
        }
    }

    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Literal { finder, .. } => finder.find(text.as_bytes()).is_some(),
            Self::Automaton { index, cjk_prefix } => {
                let Some(prefix) = cjk_prefix.as_ref().filter(|_| text.len() >= 8_192) else {
                    return index.is_match(text);
                };
                let Some(start) = prefix.find(text.as_bytes()) else {
                    return false;
                };
                index.is_match(text.get(start..).unwrap_or(text))
            }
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

    fn delete_required_byte(&self) -> u8 {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the delete prefilter requires a single-literal index");
        };
        *finder
            .needle()
            .last()
            .expect("indexed literals are nonempty")
    }

    /// A delete-only transform cannot produce a literal's final byte if it is
    /// absent from the original input.
    pub(crate) fn is_delete_literal_possible(&self, text: &str) -> bool {
        memchr::memchr(self.delete_required_byte(), text.as_bytes()).is_some()
    }

    /// For one literal and one transform, probe for an early proof without
    /// allocating the view. If the prefix cannot prove a match, use the exact
    /// materialized path for the full input, including across the probe edge.
    pub(crate) fn is_match_in_view(&self, pipeline: ProcessType, text: &str) -> bool {
        self.is_match_in_view_filtered(pipeline, text, None)
    }

    /// Compose a multi-stage scalar mapping over a bounded prefix to prove an
    /// early literal hit without allocating intermediate views. Any miss or
    /// budget abort uses the exact fully materialized path.
    pub(crate) fn is_match_in_fused_view(&self, pipeline: ProcessType, text: &str) -> bool {
        const MIN_TEXT_BYTES: usize = 8 * 1024;
        const PROBE_BYTES: usize = 16;
        // Only inspect the short byte prefix after the long-input gate; this
        // avoids work on the small-input path and never slices UTF-8 text.
        if text.len() >= MIN_TEXT_BYTES
            && text.as_bytes()[..PROBE_BYTES]
                .iter()
                .any(|byte| !byte.is_ascii())
            && let Self::Literal { finder, prefix } = self
            && !prefix.is_empty()
        {
            let needle = finder.needle();
            let mut matched = 0;
            if pipeline.probe_prefix_fused(text, PROBE_BYTES, |bytes| {
                kmp_consume(needle, prefix, &mut matched, bytes)
            }) == Some(true)
            {
                return true;
            }
        }
        self.is_match(&pipeline.apply(text))
    }

    /// Delete only removes bytes, so a missing needle byte rules out a match.
    /// Apply this after the cheap transformed-prefix proof to skip a full
    /// projection on obvious misses.
    pub(crate) fn is_match_in_delete_view(&self, text: &str) -> bool {
        let required = self.delete_required_byte();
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
        if pipeline.one_stage()
            && text.len() > PROBE_BYTES
            && let Self::Literal { finder, prefix } = self
            && !prefix.is_empty()
        {
            let needle = finder.needle();
            let mut matched = 0;
            if pipeline.probe_prefix(text, PROBE_BYTES, |bytes| {
                kmp_consume(needle, prefix, &mut matched, bytes)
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
            Self::Automaton { index, cjk_prefix } => {
                let start = if text.len() >= 8_192 {
                    match cjk_prefix
                        .as_ref()
                        .and_then(|prefix| prefix.find(text.as_bytes()))
                    {
                        Some(start) => start,
                        None if cjk_prefix.is_some() => return ControlFlow::Continue(()),
                        None => 0,
                    }
                } else {
                    0
                };
                let input = Input::new(text).range(start..);
                for hit in index.find_overlapping_iter(input) {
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

#[inline(always)]
fn kmp_consume(needle: &[u8], prefix: &[usize], matched: &mut usize, bytes: &[u8]) -> bool {
    for &byte in bytes {
        while *matched > 0 && needle[*matched] != byte {
            *matched = prefix[*matched - 1];
        }
        if needle[*matched] == byte {
            *matched += 1;
            if *matched == needle.len() {
                return true;
            }
        }
    }
    false
}

fn shared_unicode_prefix(literals: &[&str]) -> Option<Finder<'static>> {
    let (first, rest) = literals.split_first()?;
    let mut common_bytes = first.len();
    for literal in rest {
        common_bytes = common_bytes.min(
            first
                .bytes()
                .zip(literal.bytes())
                .take_while(|(left, right)| left == right)
                .count(),
        );
        if common_bytes == 0 {
            return None;
        }
    }
    while !first.is_char_boundary(common_bytes) {
        common_bytes -= 1;
    }
    let prefix = &first[..common_bytes];
    (prefix.len() >= 3 && !prefix.is_ascii()).then(|| Finder::new(prefix).into_owned())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_unicode_dictionary_prefix_filter_preserves_presence() {
        let literals = (0..1_024)
            .map(|id| format!("字-{id:06}!"))
            .collect::<Vec<_>>();
        let words = literals.iter().map(String::as_str).collect::<Vec<_>>();
        let index = Index::build(&words, false, SearchBackend::Auto, true).unwrap();
        let Index::Automaton { cjk_prefix, .. } = &index else {
            panic!("large dictionaries use the automaton backend");
        };
        assert!(cjk_prefix.is_some());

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
        assert!(shared_unicode_prefix(&["中a", "乒b"]).is_none());

        let small = Index::build(&["字-a", "字-b"], false, SearchBackend::Auto, true).unwrap();
        let Index::Automaton { cjk_prefix, .. } = small else {
            panic!("multiple literals use the automaton backend");
        };
        assert!(cjk_prefix.is_none());
    }
}
