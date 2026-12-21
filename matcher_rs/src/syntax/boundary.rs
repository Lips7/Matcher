// A guard is a set of allowed edge classes. The class index is left + 2*right.
// Union merges repeated alternatives without counting a single span twice.
use std::ops::Range;

pub(crate) type Guard = u8;
pub(crate) const UNCONDITIONAL: Guard = 0b1111;
pub(crate) const BOTH_EDGES: Guard = 0b1000;

pub(super) fn parse(text: &str) -> (&str, Guard) {
    let (text, left) = text
        .strip_prefix(r"\b")
        .map_or((text, UNCONDITIONAL), |s| (s, 0b1010));
    let (text, right) = text
        .strip_suffix(r"\b")
        .map_or((text, UNCONDITIONAL), |s| (s, 0b1100));
    (text, left & right)
}

// Preserve the original byte-based contract, including non-ASCII punctuation.
#[inline]
fn word(byte: u8) -> bool {
    byte >= 128 || byte.is_ascii_alphanumeric() || byte == b'_'
}

#[inline]
pub(crate) fn class(text: &[u8], span: &Range<usize>) -> Guard {
    let left = span.start == 0 || !word(text[span.start - 1]) || !word(text[span.start]);
    let right = span.end == text.len() || !word(text[span.end - 1]) || !word(text[span.end]);
    1 << (u8::from(left) | (u8::from(right) << 1))
}
