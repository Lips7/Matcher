use super::{
    Dfa, Hit, Index, MIN_BLOCK_BYTES, Start,
    dense::{Cursor, State},
};

// Group independent loads and avoid short-circuiting the four match checks.
#[inline(always)]
fn advance(dfa: &Dfa, cursors: &mut [Cursor<'_, false>; 4], bytes: [u8; 4]) -> Option<[State; 4]> {
    let states = [
        cursors[0].advance(bytes[0]),
        cursors[1].advance(bytes[1]),
        cursors[2].advance(bytes[2]),
        cursors[3].advance(bytes[3]),
    ];
    (dfa.is_match(states[0])
        | dfa.is_match(states[1])
        | dfa.is_match(states[2])
        | dfa.is_match(states[3]))
    .then_some(states)
}

pub(crate) enum BatchAction {
    Continue,
    SkipSuffixes,
    Retire,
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

// At most three rows remain. Probe for an early witness before dividing
// a row among independent lanes. After a full pattern width any live
// prefix starts in this slice, so the parallel scan can restart here.
#[inline(never)]
fn prepare_witnesses(dfa: &Dfa, cursors: &mut [Cursor<'_, false>; 4], bytes: &mut [&[u8]; 4]) {
    use super::MAX_OVERLAP_PATTERN as WIDTH;
    if dfa.max_pattern_len() > WIDTH {
        return;
    }
    'row: for (cursor, rest) in cursors.iter_mut().zip(bytes) {
        if rest.len() < 2 * WIDTH {
            continue;
        }
        for (i, &b) in rest[..WIDTH].iter().enumerate() {
            let mut next = *cursor;
            if dfa.is_match(next.advance(b)) {
                *rest = &rest[i..];
                continue 'row;
            }
            *cursor = next;
        }
        cursor.reset();
        *rest = dfa.witness_suffix(rest, WIDTH);
    }
}

// Resume at the last possible start of a crossing pattern. The prefix
// restores DFA state, but its earlier ends have already been delivered.
#[inline(never)]
fn finish_ordered(dfa: &Dfa, text: &[u8], done: usize, hit: &mut dyn FnMut(State, usize) -> bool) {
    use std::ops::ControlFlow::{Break, Continue};
    let start = done.saturating_sub(dfa.max_pattern_len() - 1);
    let _ = dfa.ordered(text, start, &mut |state, end| {
        if end > done && hit(state, end) {
            Break(())
        } else {
            Continue(())
        }
    });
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
        mut emit: impl FnMut(usize, usize, usize, usize, usize) -> BatchAction,
    ) {
        self.scan::<true>(texts, |lane, id, dfa, state, end| {
            for pattern in dfa.outputs(state) {
                match emit(lane, id, pattern, end - dfa.pattern_len(pattern), end) {
                    BatchAction::Continue => {}
                    // A pattern's suffix chain is fixed. Its first delivery
                    // in this document already covered every shorter suffix.
                    BatchAction::SkipSuffixes => break,
                    BatchAction::Retire => return true,
                }
            }
            false
        });
    }

    // Refill a lane when its document ends or its visitor retires it. A short
    // final group drains independently, preserving the state already consumed.
    // Isolate the four transition chains from the caller's live registers.
    #[inline(never)]
    fn scan<const ORDERED: bool>(
        &self,
        texts: &[&str],
        mut hit: impl FnMut(usize, usize, &Dfa, State, usize) -> bool,
    ) {
        let dfa = self.dfa;

        let mut pending = texts
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty() && (!ORDERED || s.len() < MIN_BLOCK_BYTES))
            .filter_map(|(id, text)| {
                let text = if self.skip_ascii {
                    super::start::ascii_prefix(text)?.1
                } else {
                    text
                };
                Some((id, text.as_bytes()))
            });
        let mut cursors = [dfa.cursor(); 4];
        let mut ids = [0; 4];
        let mut bytes: [&[u8]; 4] = [&[]; 4];
        loop {
            for lane in 0..4 {
                if !bytes[lane].is_empty() {
                    continue;
                }
                if let Some((id, text)) = pending.next() {
                    cursors[lane].reset();
                    ids[lane] = id;
                    bytes[lane] = text;
                } else {
                    if !ORDERED {
                        prepare_witnesses(dfa, &mut cursors, &mut bytes);
                    }
                    for (j, mut cursor) in cursors.into_iter().enumerate() {
                        if ORDERED && dfa.can_split(bytes[j].len()) {
                            let row = ids[j];
                            let text = texts[row].as_bytes();
                            finish_ordered(
                                dfa,
                                text,
                                text.len() - bytes[j].len(),
                                &mut |state, end| hit(j, row, dfa, state, end),
                            );
                            continue;
                        }
                        for (i, &byte) in bytes[j].iter().enumerate() {
                            let state = cursor.advance(byte);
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
                let matched = advance(dfa, &mut cursors, [a[pos], b[pos], c[pos], d[pos]]);
                pos += 1;
                if let Some(states) = matched {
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
