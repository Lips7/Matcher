use std::ops::{ControlFlow, Range};

use daachorse::{
    CharwiseDoubleArrayAhoCorasick, DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder,
};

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

    #[cfg(feature = "diagnostics")]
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

    #[cfg(feature = "diagnostics")]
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
#[path = "../../tests/unit/search/charwise.rs"]
mod charwise_tests;

#[cfg(test)]
#[path = "../../tests/unit/search/bytewise.rs"]
mod bytewise_tests;
