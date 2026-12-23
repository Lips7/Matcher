use super::{Index, PackedRules, PrefixIndex};
use crate::{Match, search::EarlyIndex};
use std::ops::{ControlFlow, Range};

// All words are entirely ASCII or entirely non-ASCII. This proof lets
// each alphabet have its own scanner and makes every cut a UTF-8 boundary.
pub(crate) struct SplitIndex {
    pub(super) joined: Option<Box<Index>>,
    early: Option<Box<EarlyIndex>>,
    ascii: Index,
    other: Box<PrefixIndex>,
}

// Sorted UTF-8 puts ASCII starts first. A literal containing both alphabets
// could cross a run boundary and makes both split strategies invalid.
pub(super) fn alphabet_boundary(words: &[&str]) -> Option<usize> {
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
    pub(super) fn build(words: &[&str], split: usize) -> Option<Box<Self>> {
        let (ascii, other) = words.split_at(split);
        let other = PrefixIndex::build_at(other, split)?;
        let mut ascii = Index::build(ascii, false).ok()?;
        ascii.prepare_first(&words[..split]);
        let joined = Index::lane_dfa(words);
        let early = if joined.is_none() {
            EarlyIndex::build(&ascii, &words[..split], 0)
        } else {
            None
        };
        Some(Box::new(Self {
            early,
            ascii,
            other,
            joined,
        }))
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        size_of::<Self>()
            + self.early.as_ref().map_or(0, |i| i.heap_bytes())
            + self
                .joined
                .as_ref()
                .map_or(0, |i| size_of::<Index>() + i.heap_bytes())
            + self.ascii.heap_bytes()
            + self.other.heap_bytes()
    }

    pub(crate) fn is_match(&self, rules: &PackedRules, text: &str) -> bool {
        self.witness(
            text,
            |run| {
                self.early
                    .as_ref()
                    .map_or_else(
                        || self.ascii.is_match(run),
                        |i| i.any(&self.ascii, run).is_some(),
                    )
                    .then_some(())
            },
            |run| self.other.first(rules, run).map(|_| ()),
        )
        .is_some()
    }

    pub(crate) fn any(&self, rules: &PackedRules, text: &str) -> Option<crate::RuleId> {
        self.witness(
            text,
            |run| {
                self.early
                    .as_ref()
                    .map_or_else(
                        || self.ascii.first_pattern(run),
                        |i| i.any(&self.ascii, run),
                    )
                    .map(|id| rules.id(id))
            },
            |run| self.other.first(rules, run).map(|m| m.id),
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

    pub(crate) fn first(&self, rules: &PackedRules, text: &str) -> Option<Match> {
        let first = |s: &str| match &self.early {
            Some(index) => index.first_in(&self.ascii, s),
            None => self.ascii.earliest_pattern(s),
        };
        // A longer word spanning the cut could start before the current
        // winner. Only publish a result when the maximum width rules it out.
        if let Some(probe) = ascii_probe(text)
            && let Some((start, end, id)) = first(probe)
            && (start == 0 || self.ascii.max_pattern_len() <= probe.len() - start)
        {
            return Some(Match {
                id: rules.id(id),
                start,
                end,
            });
        }
        runs(text).find_map(|(offset, run)| {
            let mut hit = if run.as_bytes()[0].is_ascii() {
                let (start, end, id) = first(run)?;
                Match {
                    id: rules.id(id),
                    start,
                    end,
                }
            } else {
                self.other.first(rules, run)?
            };
            hit.start += offset;
            hit.end += offset;
            Some(hit)
        })
    }

    pub(crate) fn visit(
        &self,
        rules: &PackedRules,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        // Frequent alphabet changes can cost more than full DFA transitions.
        // Probe only when the joint index is already available for batches.
        if let Some(joint) = &self.joined
            && text.len() >= crate::search::MIN_BLOCK_BYTES
            && text.as_bytes()[..256]
                .as_chunks::<64>()
                .0
                .iter()
                .all(|w| !w.is_ascii() && w.iter().any(u8::is_ascii))
        {
            return joint.exhaustive(text, hit);
        }
        runs(text).try_for_each(|(offset, s)| {
            let emit = |id, r: Range<usize>| hit(id, offset + r.start..offset + r.end);
            if s.as_bytes()[0].is_ascii() {
                self.ascii.exhaustive(s, emit)
            } else {
                self.other.visit(rules, s, emit)
            }
        })
    }
}

fn ascii_probe(text: &str) -> Option<&str> {
    const PROBE: usize = 512;
    (text.len() > PROBE && text.as_bytes()[..PROBE].is_ascii()).then(|| &text[..PROBE])
}

fn runs(text: &str) -> impl Iterator<Item = (usize, &str)> {
    const HIGH: u128 = u128::from_ne_bytes([0x80; 16]);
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
            // A vector step can stop inside a scalar. The byte loop below
            // consumes all remaining continuation bytes before slicing.
            while pos + 16 <= bytes.len()
                && u128::from_ne_bytes(bytes[pos..pos + 16].try_into().unwrap()) & HIGH == HIGH
            {
                pos += 16;
            }
        }
        while pos < bytes.len() && bytes[pos].is_ascii() == ascii {
            pos += 1;
        }
        Some((start, &text[start..pos]))
    })
}

#[cfg(test)]
#[path = "../../../tests/unit/compiler/plain/split.rs"]
mod tests;
