// A guard is a set of allowed edge classes. The class index is left + 2*right.
// Union merges repeated alternatives without counting a single span twice.
use std::ops::Range;

pub(crate) type Guard = u8;
pub(crate) const UNCONDITIONAL: Guard = 0b1111;
pub(crate) const BOTH_EDGES: Guard = 0b1000;

pub(super) const LEFT: Guard = 0b1010;
pub(super) const RIGHT: Guard = 0b1100;

pub(super) fn parse(text: &str) -> (&str, Guard) {
    let (text, left) = text
        .strip_prefix(r"\b")
        .map_or((text, UNCONDITIONAL), |s| (s, LEFT));
    let (text, right) = text
        .strip_suffix(r"\b")
        .map_or((text, UNCONDITIONAL), |s| (s, RIGHT));
    (text, left & right)
}

// The source and the two normalized edges may have different word classes.
static EDGES: &[u8; 0x110000] = include_bytes!(concat!(env!("OUT_DIR"), "/word_edges.bin"));

fn word(ch: char) -> bool {
    EDGES[ch as usize] & 1 != 0
}

// An edge next to a nonword character always passes. Make guards that
// differ only on impossible edge classes equivalent.
pub(super) fn normalize(guard: Guard, literal: &str) -> Guard {
    if guard == UNCONDITIONAL {
        return guard;
    }
    let mut guard = guard;
    if !literal.chars().next().is_some_and(word) {
        guard = (guard & LEFT) | ((guard & LEFT) >> 1);
    }
    if !literal.chars().next_back().is_some_and(word) {
        guard = (guard & RIGHT) | ((guard & RIGHT) >> 2);
    }
    guard
}

#[inline]
pub(crate) fn class(text: &str, span: &Range<usize>) -> Guard {
    // Nonword edges already accept both neighbor classes after normalize().
    let left = !text[..span.start].chars().next_back().is_some_and(word);
    let right = !text[span.end..].chars().next().is_some_and(word);
    1 << (u8::from(left) | (u8::from(right) << 1))
}

// With a nonempty replacement for every input scalar the immediate
// neighbors supply both edges, including the last/first of an expansion.
#[inline]
pub(crate) fn normalized_class(text: &str, span: &Range<usize>) -> Guard {
    let left = !text[..span.start]
        .chars()
        .next_back()
        .is_some_and(|c| EDGES[c as usize] & 2 != 0);
    let right = !text[span.end..]
        .chars()
        .next()
        .is_some_and(|c| EDGES[c as usize] & 4 != 0);
    1 << (u8::from(left) | (u8::from(right) << 1))
}

#[cfg(test)]
#[path = "../../tests/unit/boundary.rs"]
mod tests;
