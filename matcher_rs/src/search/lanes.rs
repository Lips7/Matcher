//! Exhaustive plain searches can advance four independent DFA states to
//! reduce the dependency chain between byte transitions. Each lane warms up
//! on the preceding maximum-pattern overlap and owns hits by end offset.
//! Blocks and lanes are drained in input order. On buffer overflow the
//! ordinary iterator resumes at the block overlap; the caller's Seen set
//! removes replayed IDs.

use aho_corasick::{
    Anchored, Input,
    automaton::{Automaton, StateID},
    dfa::DFA,
};

use super::{Backend, Index};

pub(crate) const MIN_BLOCK_BYTES: usize = 4096;
pub(super) const MAX_OVERLAP_PATTERN: usize = 64;
const BLOCK: usize = 8192;
const CAPACITY: usize = 128;

// Group independent loads and avoid short-circuiting the four match checks.
// A lane can own a quarter of a long input or a complete batch document.
#[inline(always)]
pub(super) fn advance(dfa: &DFA, states: &mut [StateID; 4], bytes: [u8; 4]) -> bool {
    *states = [
        dfa.next_state(Anchored::No, states[0], bytes[0]),
        dfa.next_state(Anchored::No, states[1], bytes[1]),
        dfa.next_state(Anchored::No, states[2], bytes[2]),
        dfa.next_state(Anchored::No, states[3], bytes[3]),
    ];
    dfa.is_match(states[0])
        | dfa.is_match(states[1])
        | dfa.is_match(states[2])
        | dfa.is_match(states[3])
}

struct LaneHits {
    ids: [[u32; CAPACITY]; 4],
    counts: [usize; 4],
}

impl LaneHits {
    fn empty() -> Self {
        Self {
            ids: [[0; CAPACITY]; 4],
            counts: [0; 4],
        }
    }

    fn record(&mut self, dfa: &DFA, state: StateID, lane: usize) -> bool {
        for m in 0..dfa.match_len(state) {
            if self.counts[lane] == CAPACITY {
                return false;
            }
            self.ids[lane][self.counts[lane]] = dfa.match_pattern(state, m).as_usize() as u32;
            self.counts[lane] += 1;
        }
        true
    }

    fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.ids
            .iter()
            .zip(self.counts)
            .flat_map(|(ids, count)| ids[..count].iter().map(|&id| id as usize))
    }
}

pub(crate) struct PlainBlocks<'a> {
    dfa: &'a DFA,
    bytes: &'a [u8],
    overlap: usize,
}

impl Index {
    pub(crate) fn plain_blocks<'a>(&'a self, text: &'a str) -> Option<PlainBlocks<'a>> {
        let Self::Automaton {
            index: Backend::Dfa(dfa),
            start,
            max_len,
            ..
        } = self
        else {
            return None;
        };
        if text.len() < MIN_BLOCK_BYTES
            || *max_len == 0
            || *max_len > MAX_OVERLAP_PATTERN
            || dfa.prefilter().is_some()
            || dfa.patterns_len() > u32::MAX as usize
        {
            return None;
        }
        let bytes = match start.offset(text) {
            Some(start) => &text.as_bytes()[start..],
            None => &[],
        };
        Some(PlainBlocks {
            dfa,
            bytes,
            overlap: max_len - 1,
        })
    }
}

impl PlainBlocks<'_> {
    // The caller retains its Seen set across blocks and the fallback. Replayed
    // overlap can only contain IDs already delivered by an earlier block.
    pub(crate) fn visit(&self, mut on_id: impl FnMut(usize) -> bool) {
        for begin in (0..self.bytes.len()).step_by(BLOCK) {
            let end = begin.saturating_add(BLOCK).min(self.bytes.len());
            if let Some(hits) = self.scan_block(begin, end) {
                for id in hits.iter() {
                    if on_id(id) {
                        return;
                    }
                }
            } else {
                // Continue from this block using the ordinary ordered iterator.
                let from = begin.saturating_sub(self.overlap);
                let hits = self
                    .dfa
                    .try_find_overlapping_iter(Input::new(&self.bytes[from..]))
                    .expect("standard DFA");
                for hit in hits {
                    if on_id(hit.pattern().as_usize()) {
                        return;
                    }
                }
                return;
            }
        }
    }

    fn scan_block(&self, begin: usize, end: usize) -> Option<LaneHits> {
        // A prefix filter can leave a tiny suffix. Use the ordered
        // iterator from here without repeating the prefix search.
        if end - begin < 64 {
            return None;
        }
        let quarter = (end - begin) / 4;
        let initial = self.dfa.start_state(Anchored::No).expect("unanchored DFA");
        let mut states = [initial; 4];
        // Warm each lane with preceding bytes to preserve boundary matches.
        for (lane, state) in states.iter_mut().enumerate() {
            let start = begin + lane * quarter;
            for &byte in &self.bytes[start.saturating_sub(self.overlap)..start] {
                *state = self.dfa.next_state(Anchored::No, *state, byte);
            }
        }
        // Advance independent quarters together before handling the rare hits.
        let (a, rest) = self.bytes[begin..end].split_at(quarter);
        let (b, rest) = rest.split_at(quarter);
        let (c, rest) = rest.split_at(quarter);
        let (d, tail) = rest.split_at(quarter);
        let mut hits = LaneHits::empty();
        for step in 0..quarter {
            if !advance(self.dfa, &mut states, [a[step], b[step], c[step], d[step]]) {
                continue;
            }
            for (lane, state) in states.iter().copied().enumerate() {
                if self.dfa.is_match(state) && !hits.record(self.dfa, state, lane) {
                    return None;
                }
            }
        }
        for &byte in tail {
            let state = self.dfa.next_state(Anchored::No, states[3], byte);
            states[3] = state;
            if self.dfa.is_match(state) && !hits.record(self.dfa, state, 3) {
                return None;
            }
        }
        Some(hits)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use aho_corasick::{AhoCorasick, AhoCorasickKind};

    use super::super::{Backend, Index};
    use crate::{ProcessType, SimpleMatcher, SimpleResult};

    fn distinct(ids: impl Iterator<Item = usize>, count: usize) -> Vec<usize> {
        let mut seen = vec![false; count];
        ids.filter(|&id| !std::mem::replace(&mut seen[id], true))
            .collect()
    }

    #[test]
    fn ordered_blocks_match_reference_and_fallback() {
        let mut words: Vec<String> = ["a", "b", "c", "d", "ab", "abc", "bc", "中", "中abc"]
            .map(str::to_owned)
            .into();
        words.extend((0..120).map(|i| format!("P{i:03}")));
        words.push("Z".repeat(64));
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        let index = Index::build(&refs, false).unwrap();
        assert!(matches!(
            &index,
            Index::Automaton {
                index: Backend::Dfa(_),
                ..
            }
        ));
        let reference = AhoCorasick::builder()
            .kind(Some(AhoCorasickKind::DFA))
            .prefilter(false)
            .build(&refs)
            .unwrap();
        let matcher = words
            .iter()
            .enumerate()
            .fold(SimpleMatcher::builder(), |b, (id, w)| {
                b.add_word(ProcessType::NONE, id as u32, w.as_str())
            })
            .build()
            .unwrap();
        assert!(index.plain_blocks("").is_none());
        assert!(index.plain_blocks(&"x".repeat(4095)).is_none());
        assert!(index.plain_blocks(&"x".repeat(4096)).is_some());

        let mut docs = vec![
            format!(
                "{}{}P042{}{}",
                "中".repeat(16),
                "~".repeat(4096),
                "~".repeat(4096),
                "中".repeat(16)
            ),
            format!(
                "{}P042{}{}",
                "~".repeat(32),
                "~".repeat(4096),
                "中".repeat(16)
            ),
            format!(
                "{}P042{}{}",
                "中".repeat(16),
                "~".repeat(4096),
                "~".repeat(32)
            ),
        ];
        for extra in 0..=3 {
            let len = 2 * 8192 + extra;
            let mut bytes = vec![b'x'; len];
            for boundary in [2048, 4096, 6144, 8192, 10240, 12288, 14336] {
                bytes[boundary - 2..boundary + 4].copy_from_slice("中abc".as_bytes());
            }
            bytes[8192 - 32..8192 + 32].fill(b'Z');
            // For tails of 1, 2 and 3 bytes this hit crosses the final
            // boundary.
            bytes[len - 4..].copy_from_slice(b"P119");
            docs.push(String::from_utf8(bytes).unwrap());
        }
        // Overflow in block two replays P042, which ended in block one.
        let dense = format!(
            "{}P042{}{}P119",
            "x".repeat(8192 - 4),
            "x".repeat(100),
            "abc".repeat(2000)
        );
        let blocks = index.plain_blocks(&dense).unwrap();
        assert!(blocks.scan_block(0, 8192).is_some());
        assert!(blocks.scan_block(8192, dense.len()).is_none());
        docs.push(dense);
        for text in &docs {
            let expected = distinct(
                reference
                    .find_overlapping_iter(text)
                    .map(|h| h.pattern().as_usize()),
                words.len(),
            );
            let mut delivered = Vec::new();
            index.plain_blocks(text).unwrap().visit(|id| {
                delivered.push(id);
                false
            });
            assert_eq!(distinct(delivered.into_iter(), words.len()), expected);
            let mut callback = vec![u32::MAX];
            matcher.for_each_match(text, |r| {
                callback.push(r.word_id);
                false
            });
            let mut output = vec![SimpleResult {
                word_id: u32::MAX,
                word: Cow::Borrowed("sentinel"),
            }];
            matcher.process_into(text, &mut output);
            assert_eq!(output[0].word, "sentinel");
            assert_eq!(
                output.iter().map(|r| r.word_id).collect::<Vec<_>>(),
                callback
            );
        }
        let long_word = "Z".repeat(65);
        let mut long_words = refs.clone();
        long_words.push(&long_word);
        let long = Index::build(&long_words, false).unwrap();
        assert!(matches!(&long, Index::Automaton { max_len: 65, .. }));
        assert!(long.plain_blocks(&"x".repeat(8192)).is_none());
    }
}
