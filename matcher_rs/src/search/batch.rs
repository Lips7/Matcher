use super::{Dfa, Hit, Index, MIN_BLOCK_BYTES, Start, dense::State};

// Group independent loads and avoid short-circuiting the four match checks.
#[inline(always)]
fn advance(dfa: &Dfa, states: &mut [State; 4], bytes: [u8; 4]) -> bool {
    *states = [
        dfa.next_state(states[0], bytes[0]),
        dfa.next_state(states[1], bytes[1]),
        dfa.next_state(states[2], bytes[2]),
        dfa.next_state(states[3], bytes[3]),
    ];
    dfa.is_match(states[0])
        | dfa.is_match(states[1])
        | dfa.is_match(states[2])
        | dfa.is_match(states[3])
}

pub(crate) struct BatchDfa<'a> {
    dfa: &'a Dfa,
    skip_ascii: bool,
}

impl Index {
    pub(crate) fn batch_dfa(&self) -> Option<BatchDfa<'_>> {
        let (dfa, start) = self.unfiltered_dfa()?;
        Some(BatchDfa {
            dfa,
            skip_ascii: matches!(start, Start::NonAscii),
        })
    }
}

// When the batch runs out of documents, at most three lanes are live.
// Advance two long witnesses together until either could match. Leave
// the matching byte for the normal drain so it can report both hits.
#[inline(never)]
fn skip_unmatched_pair(dfa: &Dfa, states: &mut [State; 4], bytes: &mut [&[u8]; 4]) {
    let mut long = (0..4).filter(|&i| bytes[i].len() >= MIN_BLOCK_BYTES);
    let (Some(x), Some(y)) = (long.next(), long.next()) else {
        return;
    };
    let (a, b) = (bytes[x], bytes[y]);
    let (mut left, mut right) = (states[x], states[y]);
    let mut pos = 0;
    for (&u, &v) in a.iter().zip(b) {
        let next_left = dfa.next_state(left, u);
        let next_right = dfa.next_state(right, v);
        if dfa.is_match(next_left) | dfa.is_match(next_right) {
            break;
        }
        (left, right) = (next_left, next_right);
        pos += 1;
    }
    states[x] = left;
    states[y] = right;
    bytes[x] = &a[pos..];
    bytes[y] = &b[pos..];
}

impl BatchDfa<'_> {
    // The first matching state gives the earliest end. Continue that state
    // only while a longer literal could still beat the best start. Packed
    // literals are unique, so equal ranges cannot have competing IDs.
    pub(crate) fn earliest(&self, texts: &[&str], mut emit: impl FnMut(usize, Hit)) {
        self.scan::<true>(texts, |_, row, dfa, state, end| {
            emit(row, dfa.refine(texts[row].as_bytes(), state, end));
            true
        });
    }

    pub(crate) fn first<T>(&self, texts: &[&str], output: &mut [T], result: impl Fn(usize) -> T) {
        self.scan::<false>(texts, |_, id, dfa, state, _| {
            output[id] = result(dfa.longest(state));
            true
        });
    }

    // Retire a document when the visitor has collected all its patterns.
    pub(crate) fn visit(
        &self,
        texts: &[&str],
        mut emit: impl FnMut(usize, usize, usize, usize, usize) -> bool,
    ) {
        self.scan::<true>(texts, |lane, id, dfa, state, end| {
            for pattern in dfa.outputs(state) {
                if emit(lane, id, pattern, end - dfa.pattern_len(pattern), end) {
                    return true;
                }
            }
            false
        });
    }

    // Refill a lane when its document ends or its visitor retires it. A short
    // final group drains independently, preserving the state already consumed.
    #[inline(always)]
    fn scan<const SHORT_ONLY: bool>(
        &self,
        texts: &[&str],
        mut hit: impl FnMut(usize, usize, &Dfa, State, usize) -> bool,
    ) {
        let dfa = self.dfa;
        let initial = 0;
        let mut pending = texts
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty() && (!SHORT_ONLY || s.len() < MIN_BLOCK_BYTES))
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
                    if !SHORT_ONLY {
                        skip_unmatched_pair(dfa, &mut states, &mut bytes);
                    }
                    for (j, mut state) in states.into_iter().enumerate() {
                        for (i, &byte) in bytes[j].iter().enumerate() {
                            state = dfa.next_state(state, byte);
                            if dfa.is_match(state)
                                && hit(
                                    j,
                                    ids[j],
                                    dfa,
                                    state,
                                    texts[ids[j]].len() - bytes[j].len() + i + 1,
                                )
                            {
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
                let matched = advance(dfa, &mut states, [a[pos], b[pos], c[pos], d[pos]]);
                pos += 1;
                if matched {
                    let mut retired = false;
                    for lane in 0..4 {
                        if dfa.is_match(states[lane])
                            && hit(
                                lane,
                                ids[lane],
                                dfa,
                                states[lane],
                                texts[ids[lane]].len() - bytes[lane].len() + pos,
                            )
                        {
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
#[path = "../../tests/unit/search/batch.rs"]
mod tests;
