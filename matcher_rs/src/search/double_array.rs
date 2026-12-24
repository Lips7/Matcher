use std::ops::{ControlFlow, Range};

use super::{Hit, pair::PairFilter, start::ascii_prefix, xor::Trie};

pub(super) type Charwise = super::DoubleArray<Trie<true>, CharStart>;
pub(super) type Bytewise = super::DoubleArray<Trie<false>>;

pub(crate) enum CharStart {
    Any,
    NonAscii,
    Suffix(Box<memchr::memmem::Finder<'static>>),
    Pair(Box<PairFilter>),
}

pub(super) const MIN_STREAM_DENSE_INITIALS: usize = 1_024;

impl Charwise {
    pub(super) fn build(literals: &[&str], required_final: Option<char>) -> Option<Self> {
        let index = Trie::build(literals)?;
        let start = if literals.iter().any(|s| s.as_bytes()[0].is_ascii()) {
            CharStart::Any
        } else if let Some(last) = required_final {
            let tail = super::dense::common_tail(literals);
            let mut buf = [0; 4];
            let needle = if tail.is_empty() {
                last.encode_utf8(&mut buf).as_bytes()
            } else {
                tail
            };
            CharStart::Suffix(Box::new(memchr::memmem::Finder::new(needle).into_owned()))
        } else if let Some(filter) = PairFilter::build(literals) {
            CharStart::Pair(filter)
        } else {
            CharStart::NonAscii
        };
        Some(Self::new(index, literals, start))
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
            && let CharStart::Suffix(finder) = &self.start
        {
            let bytes = text.as_bytes();
            let len = finder.needle().len();
            // The first occurrence of the last byte bounds how far we can
            // skip before verifying the entire common suffix.
            let at = memchr::memchr(finder.needle()[len - 1], bytes)?;
            let from = (at + 1).saturating_sub(len);
            // When the first possible end already completes the suffix,
            // no substring search or later candidate can improve the bound.
            let end = if bytes[from..=at] == *finder.needle() {
                at + 1
            } else {
                from + finder.find(&bytes[from..])? + len
            };
            start = text.floor_char_boundary(end.saturating_sub(self.max_len));
        }
        let (offset, suffix) = ascii_prefix(&text[start..])?;
        if let CharStart::Pair(filter) = &self.start {
            let skip = filter.offset(suffix)?;
            return Some((start + offset + skip, &suffix[skip..]));
        }
        Some((start + offset, suffix))
    }

    #[inline]
    pub(super) fn is_match(&self, text: &str) -> bool {
        self.first_pattern(text).is_some()
    }

    #[inline]
    pub(super) fn first_pattern(&self, text: &str) -> Option<usize> {
        let (_, suffix) = self.scan_suffix(text)?;
        self.index.first(suffix)
    }

    pub(super) fn earliest(&self, text: &str) -> Option<Hit> {
        let (base, suffix) = self.scan_suffix(text)?;
        let h = self.index.earliest(suffix)?;
        Some(Hit::new(base + h.start, base + h.end, h.pattern))
    }

    #[inline]
    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let Some((base, suffix)) = self.scan_suffix(text) else {
            return ControlFlow::Continue(());
        };
        self.index
            .occurrences(suffix, |id, r| hit(id, base + r.start..base + r.end))
    }
}

impl Bytewise {
    pub(super) fn build(literals: &[&str]) -> Option<Self> {
        Some(Self::new(Trie::build(literals)?, literals, ()))
    }
    #[inline]
    pub(super) fn is_match(&self, text: &str) -> bool {
        self.index.first(text).is_some()
    }
    #[inline]
    pub(super) fn first_pattern(&self, text: &str) -> Option<usize> {
        self.index.first(text)
    }
    #[inline]
    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.index.occurrences(text, hit)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/charwise.rs"]
mod charwise_tests;

#[cfg(test)]
#[path = "../../tests/unit/search/bytewise.rs"]
mod bytewise_tests;
