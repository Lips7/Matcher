//! CJK romanization replacement via page-table lookup.
//!
//! Merges Chinese Pinyin, Japanese kana Romaji, and Korean Revised Romanization
//! into a single two-stage page table. L2 entries are packed as
//! `(byte_offset << 8) | byte_length` into a shared string buffer.
//! Each entry has a build-time-prepended leading space for word separation;
//! the `RomanizeChar` variant trims this space via [`trim_romanize_packed`]
//! at construction time. All keys are non-ASCII CJK, so
//! [`skip_ascii_simd`](super::simd::skip_ascii_simd) bypasses ASCII runs.

use super::{
    filter::{CodepointFilter, FilterAction, FilterIterator},
    page_table::{
        StrReplaceFindIter, decode_page_table, page_table_lookup, replace_spans,
        trim_romanize_packed, unpack_str_ref,
    },
};

// ---------------------------------------------------------------------------
// Streaming filter (for fused romanize-scan)
// ---------------------------------------------------------------------------

/// [`CodepointFilter`] for CJK romanization.
///
/// Keeps ASCII bytes unchanged; replaces mapped CJK codepoints with their
/// romanized `&str` form via page-table lookup.
pub(crate) struct RomanizeFilter<'a> {
    l1: &'a [u16],
    l2: &'a [u32],
    strings: &'a str,
}

impl<'a> CodepointFilter<'a> for RomanizeFilter<'a> {
    #[inline(always)]
    fn filter_ascii(&self, _byte: u8) -> FilterAction<'a> {
        FilterAction::Keep
    }

    #[inline(always)]
    fn filter_codepoint(&self, cp: u32) -> FilterAction<'a> {
        if let Some(value) = page_table_lookup(cp, self.l1, self.l2)
            && let Some(s) = unpack_str_ref(value, self.strings)
        {
            FilterAction::ReplaceBytes(s.as_bytes())
        } else {
            FilterAction::Keep
        }
    }
}

// ---------------------------------------------------------------------------
// Matcher
// ---------------------------------------------------------------------------

/// Two-stage page-table matcher for CJK romanization and emoji normalization.
///
/// Each non-zero L2 entry encodes `(byte_offset << 8) | byte_length` into a
/// shared string buffer containing all replacement strings concatenated. Each
/// entry is prepended with a leading space at build time for word separation.
///
/// When `trim_space` is `true` (used by the `RomanizeChar` variant), each L2
/// entry is adjusted by [`trim_romanize_packed`] to strip the leading space.
pub(crate) struct RomanizeMatcher {
    l1: Box<[u16]>,
    l2: Box<[u32]>,
    strings: &'static str,
}

impl RomanizeMatcher {
    /// Visits the same ordered replacements used by the materialized path.
    #[cfg(feature = "_fixed_plan")]
    pub(in crate::process) fn edits<'a>(
        &'a self,
        text: &'a str,
    ) -> impl Iterator<Item = (usize, usize, &'a str)> {
        self.iter(text)
    }

    /// Returns a find iterator over romanizable codepoints in `text`.
    ///
    /// Uses `CHECK_ASCII = false` — all romanization keys are non-ASCII CJK,
    /// so ASCII runs are bulk-skipped via SIMD.
    #[inline(always)]
    fn iter<'a>(&'a self, text: &'a str) -> StrReplaceFindIter<'a, false> {
        StrReplaceFindIter {
            l1: &self.l1,
            l2: &self.l2,
            strings: self.strings,
            text,
            byte_offset: 0,
        }
    }

    /// Replaces CJK codepoints with their romanized form.
    ///
    /// Returns `None` when `text` contains no mapped codepoints.
    ///
    /// ```ignore
    /// let matcher = RomanizeMatcher::new(ROMANIZE_L1_BYTES, ROMANIZE_L2_BYTES, ROMANIZE_STR_BYTES, false);
    /// let result = matcher.replace("中国").unwrap();
    /// assert_eq!(result, " zhong guo"); // one leading space per syllable
    /// ```
    pub(crate) fn replace(&self, text: &str) -> Option<String> {
        replace_spans(text, self.iter(text))
    }

    /// Returns a streaming byte iterator over the romanized form of `text`.
    ///
    /// Used by the fused romanize-scan path to feed romanized bytes directly
    /// into the Aho-Corasick automaton without materializing the full string.
    #[inline(always)]
    pub(crate) fn filter_bytes<'a>(
        &'a self,
        text: &'a str,
    ) -> FilterIterator<'a, RomanizeFilter<'a>> {
        FilterIterator::new(
            text,
            RomanizeFilter {
                l1: &self.l1,
                l2: &self.l2,
                strings: self.strings,
            },
        )
    }

    /// Decodes L1/L2 page tables from build-time binary artifacts.
    ///
    /// When `trim_space` is `true`, L2 entries are adjusted to strip the
    /// build-time-prepended leading space (used by `RomanizeChar`).
    pub(crate) fn new(
        l1: &'static [u8],
        l2: &'static [u8],
        strings: &'static str,
        trim_space: bool,
    ) -> Self {
        let (l1, mut l2) = decode_page_table(l1, l2);
        if trim_space {
            for value in l2.iter_mut() {
                *value = trim_romanize_packed(*value, strings);
            }
        }
        Self { l1, l2, strings }
    }
}
