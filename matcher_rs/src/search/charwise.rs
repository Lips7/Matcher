//! Character automata for large CJK dictionaries without a small byte filter.

use std::ops::{ControlFlow, Range};

use daachorse::CharwiseDoubleArrayAhoCorasick;

use super::start::ascii_prefix;

pub(super) type Charwise = super::DoubleArray<CharwiseDoubleArrayAhoCorasick<u32>>;

const MIN_STREAM_DENSE_INITIALS: usize = 1_024;

impl Charwise {
    /// Return None if Daachorse cannot build the selected dictionary.
    pub(super) fn build(literals: &[&str]) -> Option<Self> {
        let index = CharwiseDoubleArrayAhoCorasick::new(literals.iter().copied()).ok()?;
        let mut result = Self::new(index, literals);
        // Compiled literals are sorted by text. This heuristic affects search
        // cost only, so other input orders still preserve match results.
        result.stream_dense = literals
            .chunk_by(|a, b| a.chars().next() == b.chars().next())
            .nth(MIN_STREAM_DENSE_INITIALS - 1)
            .is_some();
        Some(result)
    }

    pub(super) fn heap_bytes(&self) -> usize {
        self.index.heap_bytes()
    }

    // Keep sparse dictionaries on the original path before checking the
    // input prefix, avoiding dispatch overhead in small searches.
    #[inline]
    pub(super) fn is_match(&self, text: &str) -> bool {
        if !self.stream_dense {
            return ascii_prefix(text)
                .is_some_and(|(_, suffix)| self.index.find_iter(suffix).next().is_some());
        }
        self.dense_first(text).is_some()
    }

    #[inline]
    pub(super) fn first_pattern(&self, text: &str) -> Option<usize> {
        if !self.stream_dense {
            let (_, suffix) = ascii_prefix(text)?;
            return self
                .index
                .find_iter(suffix)
                .next()
                .map(|hit| hit.value() as usize);
        }
        self.dense_first(text)
    }

    #[inline]
    fn dense_first(&self, text: &str) -> Option<usize> {
        let (_, suffix) = ascii_prefix(text)?;
        if !suffix.as_bytes()[suffix.len() / 2].is_ascii() {
            // SAFETY: suffix is a complete UTF-8 string.
            unsafe { self.index.find_iter_from_iter(suffix.bytes()) }
                .next()
                .map(|hit| hit.value() as usize)
        } else {
            self.index
                .find_iter(suffix)
                .next()
                .map(|hit| hit.value() as usize)
        }
    }

    #[inline]
    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if let Some((offset, suffix)) = ascii_prefix(text) {
            for hit in self.index.find_overlapping_iter(suffix) {
                on_hit(
                    hit.value() as usize,
                    offset + hit.start()..offset + hit.end(),
                )?;
            }
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod tests {
    use aho_corasick::AhoCorasick;

    use super::*;
    use crate::search::Index;

    #[test]
    fn overlaps_offsets_and_early_exit_match_the_byte_automaton() {
        let mut words = ["一", "偁", "悂", "烃"].map(str::to_owned).to_vec();
        words.extend((0..4_096).map(|i| {
            let first = char::from_u32(0x4e00 + i * 5).unwrap();
            format!("{first}中文{}", if i % 2 == 0 { "" } else { "字" })
        }));
        words.extend(["中文".into(), "文".into(), "中文字".into()]);
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        let index = Index::build(&literals, false).unwrap();
        assert!(matches!(index, Index::Charwise(_)));
        let reference = AhoCorasick::new(&literals).unwrap();
        let long = format!(
            "{}{}中文字😀𠀀{}{}",
            "a".repeat(99_000),
            words[0],
            words[4_095],
            "中文字".repeat(50)
        );
        for text in ["ASCII only", "中文字", "😀𠀀中文字", &long] {
            assert_eq!(index.is_match(text), reference.is_match(text));
            let expected = reference
                .find_overlapping_iter(text)
                .map(|hit| (hit.pattern().as_usize(), hit.range()))
                .collect::<Vec<_>>();
            let mut actual = Vec::new();
            let _: ControlFlow<()> = index.occurrences(text, |id, span| {
                actual.push((id, span));
                ControlFlow::Continue(())
            });
            assert_eq!(actual, expected);
            let stopped = index.occurrences(text, |id, span| ControlFlow::Break((id, span)));
            assert_eq!(stopped.break_value(), expected.first().cloned());
        }
    }

    #[test]
    fn shared_bytes_and_supplementary_patterns_use_the_byte_automaton() {
        let mut words = (0..4_096)
            .map(|i| format!("{}域服务站", char::from_u32(0x4e00 + i * 5).unwrap()))
            .collect::<Vec<_>>();
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(matches!(
            Index::build(&literals, false).unwrap(),
            Index::Automaton { .. }
        ));
        words.push("中𠀀服务站".into());
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(matches!(
            Index::build(&literals, false).unwrap(),
            Index::Automaton { .. }
        ));
    }

    #[test]
    fn dense_first_hits_match_slice_reference() {
        let mut words = vec!["一", "偁", "悂", "烃"]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        words.extend(
            (0..MIN_STREAM_DENSE_INITIALS)
                .map(|i| format!("{}词语", char::from_u32(0x4e00 + i as u32 * 5).unwrap())),
        );
        words.sort_unstable();
        let literals: Vec<_> = words.iter().map(String::as_str).collect();
        let index = Index::build(&literals, false).unwrap();
        let Index::Charwise(ref charwise) = index else {
            panic!("expected charwise")
        };
        assert!(charwise.stream_dense);
        let reference = AhoCorasick::new(&literals).unwrap();
        let continuation = "一词语一词语一a";
        assert!(!continuation.is_char_boundary(continuation.len() / 2));
        let ascii_center = "一词语abc一词语";
        assert!(ascii_center.as_bytes()[ascii_center.len() / 2].is_ascii());
        for text in [
            String::new(),
            "ASCII miss".into(),
            "😀无关".into(),
            continuation.into(),
            ascii_center.into(),
            format!("{}一词语", "x".repeat(128)),
        ] {
            let expected = reference.find(&text).map(|hit| hit.pattern().as_usize());
            assert_eq!(index.first_pattern(&text), expected, "{text:?}");
            assert_eq!(index.is_match(&text), expected.is_some(), "{text:?}");
        }
    }
}
