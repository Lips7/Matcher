use aho_corasick::{
    Anchored,
    automaton::{Automaton, StateID},
    dfa::DFA,
};

use super::{Backend, Index, MIN_BLOCK_BYTES, Start, lanes::advance};

pub(crate) struct BatchDfa<'a> {
    dfa: &'a DFA,
    skip_ascii: bool,
}

impl Index {
    pub(crate) fn batch_dfa(&self) -> Option<BatchDfa<'_>> {
        match self {
            Self::Automaton {
                index: Backend::Dfa(dfa),
                start,
                ..
            } if dfa.prefilter().is_none() => Some(BatchDfa {
                dfa,
                skip_ascii: matches!(start, Start::NonAscii),
            }),
            _ => None,
        }
    }
}

impl BatchDfa<'_> {
    // Refill a lane when its document ends or its visitor retires it. A short
    // final group drains independently, preserving the state already consumed.
    pub(crate) fn scan<const ALL: bool>(
        &self,
        texts: &[&str],
        mut hit: impl FnMut(usize, usize, &DFA, StateID) -> bool,
    ) {
        observe!(BatchScans);
        let dfa = self.dfa;
        let initial = dfa.start_state(Anchored::No).expect("unanchored DFA");
        let mut pending = texts
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty() && (!ALL || s.len() < MIN_BLOCK_BYTES))
            .filter_map(|(id, text)| {
                let text = if self.skip_ascii {
                    super::start::ascii_prefix(text)?.1
                } else {
                    text
                };
                Some((id, text.as_bytes()))
            });
        let mut states = [initial; 4];
        let mut ids = [0; 4];
        let mut bytes: [&[u8]; 4] = [&[]; 4];
        loop {
            for lane in 0..4 {
                if !bytes[lane].is_empty() {
                    continue;
                }
                if let Some((id, text)) = pending.next() {
                    states[lane] = initial;
                    ids[lane] = id;
                    bytes[lane] = text;
                } else {
                    // All matching states were handled immediately after each
                    // transition. Drain only the unread bytes in the other
                    // lanes.
                    for j in 0..4 {
                        for &byte in bytes[j] {
                            observe!(BatchTransitions);
                            states[j] = dfa.next_state(Anchored::No, states[j], byte);
                            if dfa.is_match(states[j]) && hit(j, ids[j], dfa, states[j]) {
                                break;
                            }
                        }
                    }
                    return;
                }
            }
            let [a, b, c, d] = bytes;
            let len = a.len().min(b.len()).min(c.len()).min(d.len());
            let mut pos = 0;
            while pos < len {
                observe!(BatchTransitions, 4);
                let matched = advance(dfa, &mut states, [a[pos], b[pos], c[pos], d[pos]]);
                pos += 1;
                if matched {
                    let mut retired = false;
                    for lane in 0..4 {
                        if dfa.is_match(states[lane]) && hit(lane, ids[lane], dfa, states[lane]) {
                            bytes[lane] = &[];
                            retired = true;
                        }
                    }
                    if retired {
                        break;
                    }
                }
            }
            for bytes in &mut bytes {
                if !bytes.is_empty() {
                    *bytes = &bytes[pos..];
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use aho_corasick::{Input, automaton::Automaton, dfa::DFA};

    use super::BatchDfa;

    #[test]
    fn refill_preserves_each_document_overlaps_and_final_states() {
        let dfa = DFA::builder()
            .prefilter(false)
            .build(["a", "ab", "b", "abc", "bc", "中"])
            .unwrap();
        let docs = [
            "abcabc", "ab", "", "中", "nothing", "a", "xxbc", "abc", "中abc",
        ];
        let mut hits: Vec<Vec<usize>> = vec![Vec::new(); docs.len()];
        let batch = BatchDfa {
            dfa: &dfa,
            skip_ascii: false,
        };
        batch.scan::<true>(&docs, |_, id, dfa, state| {
            for i in 0..dfa.match_len(state) {
                hits[id].push(dfa.match_pattern(state, i).as_usize());
            }
            false
        });
        for (id, doc) in docs.iter().enumerate() {
            let expected: Vec<_> = dfa
                .try_find_overlapping_iter(Input::new(doc))
                .unwrap()
                .map(|hit| hit.pattern().as_usize())
                .collect();
            assert_eq!(hits[id], expected);
        }
        let mut found = vec![false; docs.len()];
        batch.scan::<false>(&docs, |_, id, _, _| {
            found[id] = true;
            true
        });
        assert_eq!(
            found,
            docs.map(|doc| dfa.try_find(&Input::new(doc)).unwrap().is_some())
        );
    }
}
