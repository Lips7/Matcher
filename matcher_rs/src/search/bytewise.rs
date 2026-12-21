//! Byte Daachorse index for large, diverse ASCII and mixed dictionaries.
use std::ops::{ControlFlow, Range};

use daachorse::{DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder};

pub(super) type Bytewise = super::DoubleArray<DoubleArrayAhoCorasick<u32>>;

impl Bytewise {
    pub(super) fn build(literals: &[&str]) -> Option<Self> {
        // Diverse dictionary starts make the prefilter less selective.
        let index = DoubleArrayAhoCorasickBuilder::new()
            .use_prefilter(false)
            .build(literals.iter().copied())
            .ok()?;
        Some(Self::new(index, literals, ()))
    }

    pub(super) fn heap_bytes(&self) -> usize {
        self.index.heap_bytes()
    }

    #[inline]
    pub(super) fn is_match(&self, text: &str) -> bool {
        self.index.find_iter(text).next().is_some()
    }

    #[inline]
    pub(super) fn first_pattern(&self, text: &str) -> Option<usize> {
        self.index
            .find_iter(text)
            .next()
            .map(|hit| hit.value() as usize)
    }

    #[inline]
    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        for hit in self.index.find_overlapping_iter(text) {
            on_hit(hit.value() as usize, hit.start()..hit.end())?;
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod tests {
    use aho_corasick::AhoCorasick;

    use super::*;
    use crate::search::{Index, plan};

    #[test]
    fn large_diverse_dictionary_preserves_overlaps_and_offsets() {
        let mut words = [
            "abc", "def", "ghi", "jkl", "ab", "b", "bab", "xabcdefg", "bc",
        ]
        .map(str::to_owned)
        .to_vec();
        words.extend((0..16_384).map(|i| format!("word{i:05}")));
        let literals: Vec<_> = words.iter().map(String::as_str).collect();
        assert_eq!(plan::select(&literals), plan::Plan::Bytewise);
        assert_ne!(plan::folded_plan(&literals), Some(plan::Plan::Bytewise));
        let index = Index::build(&literals, false).unwrap();
        assert!(matches!(index, Index::Bytewise(_)));
        let reference = AhoCorasick::new(&literals).unwrap();
        for text in ["🙂abcabab word16383𠀀", "defghijkl", "missing"] {
            let mut actual = Vec::new();
            let _ = index.occurrences(text, |id, span| {
                actual.push((id, span.start, span.end));
                ControlFlow::<()>::Continue(())
            });
            let mut expected: Vec<_> = reference
                .find_overlapping_iter(text)
                .map(|m| (m.pattern().as_usize(), m.start(), m.end()))
                .collect();
            actual.sort_unstable();
            expected.sort_unstable();
            assert_eq!(actual, expected);
            assert_eq!(index.is_match(text), !expected.is_empty());
            if let Some(id) = index.first_pattern(text) {
                assert!(expected.iter().any(|hit| hit.0 == id));
            } else {
                assert!(expected.is_empty());
            }
        }

        for len in [127, 128, 129] {
            for body in ["", "ababa", "xabcdefg"] {
                let head = format!("🙂{body}");
                let text = format!("{head}{}", "x".repeat(len - head.len()));
                let expected = reference
                    .find_overlapping_iter(&text)
                    .map(|hit| (hit.start(), hit.end(), hit.pattern().as_usize()))
                    .min();
                assert_eq!(index.earliest_pattern(&text), expected, "{len}: {body}");
            }
        }
    }

    #[test]
    fn diverse_mixed_literals_switch_only_above_the_dfa_budget() {
        let mut words = vec!["abc", "def", "ghi", "jkl", "中", "中文", "文"];
        let padding: Vec<_> = (0..128)
            .map(|i| format!("word{i:03}{}", "x".repeat(4000)))
            .collect();
        let short: Vec<_> = padding.iter().map(|s| &s[..7]).collect();
        words.extend(short);
        words.sort_unstable();
        assert_eq!(plan::select(&words), plan::Plan::Dfa);
        words.extend(padding.iter().map(String::as_str));
        words.sort_unstable();
        assert_eq!(plan::select(&words), plan::Plan::Bytewise);
        let index = Index::build(&words, false).unwrap();
        let text = "abc中文";
        let mut spans = Vec::new();
        let _ = index.occurrences(text, |id, span| {
            assert_eq!(&text[span.clone()], words[id]);
            spans.push(span);
            ControlFlow::<()>::Continue(())
        });
        assert_eq!(spans, [0..3, 3..6, 3..9, 6..9]);
    }

    #[test]
    fn sparse_first_hit_can_lose_to_a_later_end() {
        let words = ["b", "中abc", "文中abcd"];
        let index = Index::Bytewise(Bytewise::build(&words).unwrap());
        for padding in [120, 121, 122, 128, 1024] {
            let text = format!("{}文中abcd{}", ".".repeat(padding), "中".repeat(100));
            assert_eq!(
                index.earliest_pattern(&text),
                Some((padding, padding + 10, 2))
            );
        }
    }

    #[test]
    fn common_prefix_and_unicode_keep_the_byte_automaton() {
        let words: Vec<_> = (0..16_384)
            .map(|i| format!("service-{i:05}-status"))
            .collect();
        let mut literals: Vec<_> = words.iter().map(String::as_str).collect();
        assert_eq!(plan::select(&literals), plan::Plan::Auto);
        literals[0] = "中文";
        assert_eq!(plan::select(&literals), plan::Plan::Auto);
    }
}
