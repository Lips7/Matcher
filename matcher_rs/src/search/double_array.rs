use std::ops::{ControlFlow, Range};

use super::{Hit, pair::PairFilter, start::ascii_prefix, xor::Trie};

pub(super) type Charwise = super::DoubleArray<Trie<true>, CharStart>;
pub(super) type Bytewise = super::DoubleArray<Trie<false>>;

pub(crate) enum CharStart {
    Any,
    NonAscii,
    Leads([u8; 3]),
    Suffix(Box<memchr::memmem::Finder<'static>>),
    Pair(Box<PairFilter>),
}

pub(super) const MIN_STREAM_DENSE_INITIALS: usize = 1_024;

impl CharStart {
    // A dictionary with a small set of UTF-8 lead bytes can skip whole
    // runs in other scripts as well as ASCII. Repeat the last byte to
    // fill unused slots.
    fn leads(literals: &[&str]) -> Option<Self> {
        let mut found = literals
            .chunk_by(|x, y| x.as_bytes()[0] == y.as_bytes()[0])
            .map(|chunk| chunk[0].as_bytes()[0]);
        let a = found.next()?;
        let b = found.next().unwrap_or(a);
        let c = found.next().unwrap_or(b);
        found.next().is_none().then_some(Self::Leads([a, b, c]))
    }
}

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
        } else if let Some(leads) = CharStart::leads(literals) {
            leads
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
    pub(super) fn scan_suffix<'a>(&self, text: &'a str) -> Option<(usize, &'a str)> {
        if self.ascii_start() {
            return (!text.is_empty()).then_some((0, text));
        }
        if let CharStart::Leads([a, b, c]) = self.start {
            let bytes = text.as_bytes();
            let first = *bytes.first()?;
            let at = if first == a || first == b || first == c {
                0
            } else if a == b {
                memchr::memchr(a, bytes)?
            } else if b == c {
                memchr::memchr2(a, b, bytes)?
            } else {
                memchr::memchr3(a, b, c, bytes)?
            };
            return Some((at, &text[at..]));
        }
        let mut start = 0;
        if text.len() >= 4_096
            && let CharStart::Suffix(finder) = &self.start
        {
            let end = finder.find(text.as_bytes())? + finder.needle().len();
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
