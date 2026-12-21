//! Character automata for diverse CJK and mixed dictionaries.

use std::ops::{ControlFlow, Range};

use daachorse::CharwiseDoubleArrayAhoCorasick;

use super::{pair::PairFilter, start::ascii_prefix};

pub(super) type Charwise = super::DoubleArray<CharwiseDoubleArrayAhoCorasick<u32>, CharStart>;

pub(crate) enum CharStart {
    Any,
    NonAscii,
    Suffix(char),
    Pair(Box<PairFilter>),
}

pub(super) const MIN_STREAM_DENSE_INITIALS: usize = 1_024;

impl Charwise {
    /// Return None if Daachorse cannot build the selected dictionary.
    pub(super) fn build(literals: &[&str], required_final: Option<char>) -> Option<Self> {
        let index = CharwiseDoubleArrayAhoCorasick::new(literals.iter().copied()).ok()?;
        let start = if literals.iter().any(|s| s.as_bytes()[0].is_ascii()) {
            CharStart::Any
        } else if let Some(last) = required_final {
            CharStart::Suffix(last)
        } else if let Some(filter) = PairFilter::build(literals) {
            CharStart::Pair(filter)
        } else {
            CharStart::NonAscii
        };
        let mut result = Self::new(index, literals, start);
        // Compiled literals are sorted by text. This heuristic affects search
        // cost only, so other input orders still preserve match results.
        result.stream_dense = super::plan::dense_initials(literals);
        Some(result)
    }

    pub(super) fn ascii_start(&self) -> bool {
        matches!(self.start, CharStart::Any)
    }

    /// Every possible start survives. The original automaton resolves
    /// false positives, overlaps and output ordering on the suffix.
    #[inline]
    fn scan_suffix<'a>(&self, text: &'a str) -> Option<(usize, &'a str)> {
        if self.ascii_start() {
            return (!text.is_empty()).then_some((0, text));
        }
        let mut start = 0;
        if text.len() >= 4_096
            && let CharStart::Suffix(last) = self.start
        {
            let mut encoded = [0; 4];
            let needle = last.encode_utf8(&mut encoded).as_bytes();
            // A missing final byte rules out every pattern. Other scalars may
            // share it, so verify the full suffix from its first possible
            // start.
            let bytes = text.as_bytes();
            let at = memchr::memchr(needle[needle.len() - 1], bytes)?;
            let from = (at + 1).saturating_sub(needle.len());
            let end = from + memchr::memmem::find(&bytes[from..], needle)? + needle.len();
            start = text.floor_char_boundary(end.saturating_sub(self.max_len));
        }
        let (offset, suffix) = ascii_prefix(&text[start..])?;
        if let CharStart::Pair(filter) = &self.start {
            let skip = filter.offset(suffix)?;
            return Some((start + offset + skip, &suffix[skip..]));
        }
        Some((start + offset, suffix))
    }

    pub(super) fn heap_bytes(&self) -> usize {
        self.index.heap_bytes()
            + match &self.start {
                CharStart::Pair(filter) => size_of_val(&**filter),
                _ => 0,
            }
    }

    // Keep sparse dictionaries on the original path before checking the
    // input prefix, avoiding dispatch overhead in small searches.
    #[inline]
    pub(super) fn is_match(&self, text: &str) -> bool {
        if !self.stream_dense {
            return self
                .scan_suffix(text)
                .is_some_and(|(_, suffix)| self.index.find_iter(suffix).next().is_some());
        }
        self.dense_first(text).is_some()
    }

    #[inline]
    pub(super) fn first_pattern(&self, text: &str) -> Option<usize> {
        if !self.stream_dense {
            let (_, suffix) = self.scan_suffix(text)?;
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
        let (_, suffix) = self.scan_suffix(text)?;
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
        if let Some((offset, suffix)) = self.scan_suffix(text) {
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

    #[cfg(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    ))]
    #[test]
    fn pair_filter_preserves_collisions_overlaps_and_offsets() {
        // These first two pairs map to the same slot with different tags.
        let literals = [
            "一一",
            "乀乀",
            "一一一",
            "中文",
            "文字",
            "中文字",
            "한글",
            "あい",
        ];
        let index = Charwise::build(&literals, None).unwrap();
        assert!(matches!(index.start, CharStart::Pair(_)));
        let index = Index::Charwise(index);
        let reference = AhoCorasick::new(literals).unwrap();
        for pad in 0..48 {
            for tail in [0, 1, 14, 15, 16, 31] {
                for hit in ["", "一一一", "乀乀", "中文字", "あい", "한글"] {
                    let text = format!("abc😀é{}{hit}{}", "x".repeat(pad), "y".repeat(tail));
                    let expected = reference
                        .find_overlapping_iter(&text)
                        .map(|m| (m.pattern().as_usize(), m.range()))
                        .collect::<Vec<_>>();
                    let mut actual = Vec::new();
                    let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
                        actual.push((id, range));
                        ControlFlow::Continue(())
                    });
                    assert_eq!(actual, expected, "{text}");
                    assert_eq!(index.is_match(&text), !expected.is_empty());
                }
            }
        }
        for invalid in ["字", "a字", "😀字", "字é", "字😀"] {
            assert!(PairFilter::build(&["中文", invalid]).is_none());
        }
    }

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
    fn shared_suffix_selects_charwise_with_byte_fallbacks() {
        let mut words = (0..4_096)
            .map(|i| format!("{}域服务站", char::from_u32(0x4e00 + i * 5).unwrap()))
            .collect::<Vec<_>>();
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(matches!(
            Index::build(&literals, false).unwrap(),
            Index::Charwise(_)
        ));
        words.push("中服务台".into());
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(matches!(
            Index::build(&literals, false).unwrap(),
            Index::Automaton { .. }
        ));
        words.pop();
        words.push("中𠀀服务站".into());
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        assert!(matches!(
            Index::build(&literals, false).unwrap(),
            Index::Automaton { .. }
        ));
    }

    #[test]
    fn required_suffix_preserves_overlaps_and_utf8_offsets() {
        let mut words = (0..4_096)
            .map(|i| format!("{}域服务站", char::from_u32(0x4e00 + i * 5).unwrap()))
            .collect::<Vec<_>>();
        words.push("服务站".into());
        words.sort_unstable();
        let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
        let index = Index::build(&literals, false).unwrap();
        let Index::Charwise(ref charwise) = index else {
            panic!("expected suffix-aware charwise index")
        };
        assert!(matches!(charwise.start, super::CharStart::Suffix('站')));
        let reference = AhoCorasick::new(&literals).unwrap();
        for text in [
            format!("{}😀站{}服务站", "界".repeat(1_400), words[0]),
            format!("{}{}服务站", "x".repeat(4_097), words[100]),
            format!("{}😀", "界".repeat(1_400)),
            "一域服务站服务站".into(),
        ] {
            assert_eq!(index.is_match(&text), reference.is_match(&text));
            assert_eq!(
                index.first_pattern(&text),
                reference.find(&text).map(|hit| hit.pattern().as_usize())
            );
            let mut actual = Vec::new();
            let _: ControlFlow<()> = index.occurrences(&text, |id, span| {
                actual.push((span.end, span.start, id));
                ControlFlow::Continue(())
            });
            let mut expected = reference
                .find_overlapping_iter(&text)
                .map(|hit| (hit.end(), hit.start(), hit.pattern().as_usize()))
                .collect::<Vec<_>>();
            actual.sort_unstable();
            expected.sort_unstable();
            assert_eq!(actual, expected);
        }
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
