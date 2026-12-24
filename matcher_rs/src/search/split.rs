use super::{Hit, Index, MIN_BLOCK_BYTES, Patterns, PrefixIndex};
use std::ops::{ControlFlow, Range};

// All words are entirely ASCII or entirely non-ASCII. This proof lets
// each alphabet have its own scanner and makes every cut a UTF-8 boundary.
pub(crate) struct SplitIndex {
    pub(crate) joined: Option<Box<Index>>,
    ascii: Index,
    other: Box<PrefixIndex>,
}

// Sorted UTF-8 puts ASCII starts first. A literal containing both alphabets
// could cross a run boundary and makes both split strategies invalid.
pub(crate) fn alphabet_boundary(words: &[&str]) -> Option<usize> {
    if !words.first()?.is_ascii() || words.last()?.is_ascii() {
        return None;
    }
    let split = words.partition_point(|w| w.as_bytes()[0].is_ascii());
    let (ascii, other) = words.split_at(split);
    (ascii.len() >= 2
        && ascii.iter().all(|w| w.is_ascii())
        && other.iter().all(|w| w.bytes().all(|b| !b.is_ascii())))
    .then_some(split)
}

impl SplitIndex {
    pub(crate) fn build(words: &[&str], split: usize) -> Option<Box<Self>> {
        let (ascii, other) = words.split_at(split);
        let other = PrefixIndex::build_at(other, split)?;
        let ascii = Index::build(ascii, false).ok()?;
        let joined = Index::lane_dfa(words);
        Some(Box::new(Self {
            ascii,
            other,
            joined,
        }))
    }

    pub(crate) fn is_match(&self, patterns: Patterns<'_>, text: &str) -> bool {
        self.witness(
            text,
            |run| self.ascii.plain_any(run).map(|_| ()),
            |run| self.other.first(patterns, run).map(|_| ()),
        )
        .is_some()
    }

    pub(crate) fn any(&self, patterns: Patterns<'_>, text: &str) -> Option<usize> {
        self.witness(
            text,
            |run| self.ascii.plain_any(run),
            |run| self.other.first(patterns, run).map(|hit| hit.pattern),
        )
    }

    // An early ASCII witness need not wait for the end of a long run.
    fn witness<T>(
        &self,
        mut text: &str,
        ascii: impl Fn(&str) -> Option<T>,
        other: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        if let Some(probe) = ascii_probe(text) {
            if let Some(hit) = ascii(probe) {
                return Some(hit);
            }
            // Retain every start that could still cross the probe boundary.
            text = &text[probe.len().saturating_sub(self.ascii.max_pattern_len() - 1)..];
        }
        runs(text).find_map(|(_, run)| {
            if run.as_bytes()[0].is_ascii() {
                ascii(run)
            } else {
                other(run)
            }
        })
    }

    pub(crate) fn first(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
        let first = |s: &str| self.ascii.plain_first(s);
        // A longer word spanning the cut could start before the current
        // winner. Only publish a result when the maximum width rules it out.
        if let Some(probe) = ascii_probe(text)
            && let Some(hit) = first(probe)
            && (hit.start == 0 || self.ascii.max_pattern_len() <= probe.len() - hit.start)
        {
            return Some(hit);
        }
        runs(text).find_map(|(offset, run)| {
            let hit = if run.as_bytes()[0].is_ascii() {
                first(run)?
            } else {
                self.other.first(patterns, run)?
            };
            Some(Hit::new(offset + hit.start, offset + hit.end, hit.pattern))
        })
    }

    pub(crate) fn visit(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        // Frequent alphabet changes can cost more than full DFA transitions.
        // Probe only when the joint index is already available for batches.
        if let Some(joint) = &self.joined
            && text.len() >= MIN_BLOCK_BYTES
            && text.as_bytes()[..256]
                .as_chunks::<64>()
                .0
                .iter()
                .all(|w| !w.is_ascii() && w.iter().any(u8::is_ascii))
        {
            return joint.exhaustive(text, hit);
        }
        // Short alternating runs prevent the ASCII scanner from using
        // independent lanes. Both dictionaries are alphabet-disjoint, so
        // each ID still receives its hits in order across two full passes.
        if text.len() >= MIN_BLOCK_BYTES
            && self.ascii.dfa().is_some_and(|dfa| !dfa.filtered())
            && runs(&text[..text.ceil_char_boundary(MIN_BLOCK_BYTES)])
                .nth(2)
                .is_some()
        {
            self.ascii.exhaustive(text, &mut hit)?;
            return self.other.visit(patterns, text, hit);
        }
        runs(text).try_for_each(|(offset, s)| {
            let emit = |id, r: Range<usize>| hit(id, offset + r.start..offset + r.end);
            if s.as_bytes()[0].is_ascii() {
                self.ascii.exhaustive(s, emit)
            } else {
                self.other.visit(patterns, s, emit)
            }
        })
    }
}

fn ascii_probe(text: &str) -> Option<&str> {
    const PROBE: usize = 512;
    (text.len() > PROBE && text.as_bytes()[..PROBE].is_ascii()).then(|| &text[..PROBE])
}

fn runs(text: &str) -> impl Iterator<Item = (usize, &str)> {
    const HIGH: u64 = u64::from_ne_bytes([0x80; 8]);
    let bytes = text.as_bytes();
    let mut pos = 0;
    std::iter::from_fn(move || {
        let ascii = bytes.get(pos)?.is_ascii();
        let start = pos;
        if ascii {
            while pos + 64 <= bytes.len() && bytes[pos..pos + 64].is_ascii() {
                pos += 64;
            }
        } else {
            const HIGH_16: u128 = u128::from_ne_bytes([0x80; 16]);
            while pos + 16 <= bytes.len()
                && u128::from_ne_bytes(bytes[pos..pos + 16].try_into().unwrap()) & HIGH_16
                    == HIGH_16
            {
                pos += 16;
            }
        }
        // In valid UTF-8, any change of the high bit crosses a scalar
        // boundary. Find the first such byte without decoding the run.
        let expected = if ascii { 0 } else { HIGH };
        while pos + 8 <= bytes.len() {
            let word = u64::from_le_bytes(bytes[pos..pos + 8].try_into().unwrap());
            let changed = (word & HIGH) ^ expected;
            if changed != 0 {
                pos += changed.trailing_zeros() as usize / 8;
                return Some((start, &text[start..pos]));
            }
            pos += 8;
        }
        while pos < bytes.len() && bytes[pos].is_ascii() == ascii {
            pos += 1;
        }
        Some((start, &text[start..pos]))
    })
}

#[cfg(test)]
#[path = "../../tests/unit/search/split.rs"]
mod tests;
