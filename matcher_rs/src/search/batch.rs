use std::ops::{ControlFlow, Range};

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

// Allow two full 64-byte blocks before paying for a second pass. Short
// rows always finish in the interleaved loop, even in a mixed batch.
const MIN_VECTOR_ROW: usize = 128;
const PREFIX: usize = 16;
const FULL: usize = 0;

pub(crate) enum BatchAction {
    Continue,
    SkipSuffixes,
    Retire,
}

pub(crate) struct BatchDfa<'a> {
    dfa: &'a Dfa,
    skip_ascii: bool,
}

const PROOF_ENDS: usize = 24;

// One complete document or an end-ordered prefix ending in a live
// state. Only rows needing the ordinary scanner have no such record.
pub(crate) struct RowEvidence<'a> {
    dfa: &'a Dfa,
    text: &'a str,
    ends: &'a [(State, u16)],
}

impl RowEvidence<'_> {
    pub(crate) fn visit<B>(
        self,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut record = |state, end: usize| {
            for pattern in self.dfa.outputs(state) {
                hit(pattern, end - self.dfa.pattern_len(pattern)..end)?;
            }
            ControlFlow::Continue(())
        };
        for &(state, end) in self.ends {
            record(state, usize::from(end))?;
        }
        // A full buffer retired its lane immediately after the last
        // saved state. Preserve crossing matches without rereading
        // the prefix or delivering any suffix chain twice.
        if self.ends.len() == PROOF_ENDS {
            let (mut state, at) = self.ends[PROOF_ENDS - 1];
            let at = usize::from(at);
            for (i, &byte) in self.text.as_bytes()[at..].iter().enumerate() {
                state = self.dfa.next_state(state, byte);
                if self.dfa.is_match(state) {
                    record(state, at + i + 1)?;
                }
            }
        }
        ControlFlow::Continue(())
    }
}

impl Index {
    pub(crate) fn proof_row_limit(&self) -> usize {
        if matches!(self, Index::Prefix(_)) {
            MIN_VECTOR_ROW
        } else {
            super::MIN_EVIDENCE_BYTES
        }
    }

    pub(crate) fn batch_dfa(&self) -> Option<BatchDfa<'_>> {
        if let Index::Prefix(prefix) = self {
            return Some(BatchDfa {
                dfa: prefix.batch.as_deref()?,
                skip_ascii: true,
            });
        }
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
    let probe = dfa.max_pattern_len().max(super::MAX_OVERLAP_PATTERN);
    'row: for (cursor, rest) in cursors.iter_mut().zip(bytes) {
        if !dfa.can_split(rest.len().saturating_sub(probe)) {
            continue;
        }
        for (i, &b) in rest[..probe].iter().enumerate() {
            let mut next = *cursor;
            if dfa.is_match(next.advance(b)) {
                *rest = &rest[i..];
                continue 'row;
            }
            *cursor = next;
        }
        cursor.reset();
        *rest = dfa.witness_suffix(rest, probe);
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
    #[inline]
    pub(crate) fn has_suffix(&self, pattern: usize) -> bool {
        self.dfa.has_suffix(pattern)
    }

    // A long row without a prefix hit would need both scanners.
    pub(crate) fn prefer_row(&self, text: &str) -> bool {
        text.len() >= MIN_VECTOR_ROW && self.dfa.probe(&text.as_bytes()[..PREFIX]).is_none()
    }

    // A capped scan gives up the all-ASCII rejection in the full DFA.
    // Keep that rejection when no row can profit from a vector suffix.
    pub(crate) fn vector_rows(&self, texts: &[&str]) -> bool {
        !self.skip_ascii
            || texts
                .iter()
                .any(|s| s.len() >= MIN_VECTOR_ROW && super::start::non_ascii_near_start(s))
    }

    // The first matching state gives the earliest end. Continue that state
    // only while a longer literal could still beat the best start. Packed
    // literals are unique, so equal ranges cannot have competing IDs.
    pub(crate) fn earliest(&self, texts: &[&str], mut emit: impl FnMut(usize, Hit)) {
        self.scan::<true, FULL>(texts, |_, row, dfa, state, end| {
            emit(row, dfa.refine(texts[row].as_bytes(), state, end));
            true
        });
    }

    pub(crate) fn exists(&self, texts: &[&str], output: &mut [bool]) {
        self.scan::<false, FULL>(texts, |_, id, _, _, _| {
            output[id] = true;
            true
        });
    }

    // A vector index can finish each unresolved long row independently.
    // The caller initializes the output to false or None, so a witness
    // (including rule zero) always changes the default. Do not allocate a
    // second list of live rows.
    pub(crate) fn first<T: Default + PartialEq>(
        &self,
        texts: &[&str],
        output: &mut [T],
        result: impl Fn(usize) -> T,
        finish: Option<impl Fn(&str) -> Option<usize>>,
    ) {
        let emit = |_: usize, id: usize, dfa: &Dfa, state: State, _: usize| {
            output[id] = result(dfa.longest(state));
            true
        };
        if let Some(finish) = finish {
            self.scan::<false, PREFIX>(texts, emit);
            // Keep every possible crossing start. The DFA prefix is byte
            // based and can end inside a scalar. Only a UTF-8 boundary
            // can begin a packed literal.
            let start = PREFIX.saturating_sub(self.dfa.max_pattern_len() - 1);
            for (text, value) in texts.iter().zip(output) {
                if text.len() >= MIN_VECTOR_ROW
                    && *value == T::default()
                    && let Some(pattern) = finish(&text[text.ceil_char_boundary(start)..])
                {
                    *value = result(pattern);
                }
            }
        } else {
            self.scan::<false, FULL>(texts, emit);
        }
    }

    // Keep accepting states in end order. A whole suffix chain takes one
    // slot. Only rows ineligible from the start return to the ordinary plan.
    pub(crate) fn evidence(
        &self,
        texts: &[&str],
        eligible: impl Fn(&str) -> bool,
        mut deliver: impl FnMut(usize, Option<RowEvidence<'_>>),
    ) {
        const TILE: usize = 64;
        const _: () = assert!(MIN_BLOCK_BYTES <= u16::MAX as usize);
        let mut hits = [[(0, 0); PROOF_ENDS]; TILE];
        for (tile, rows) in texts.chunks(TILE).enumerate() {
            let mut active = [""; TILE];
            let mut counts = [0usize; TILE];
            for (i, &text) in rows.iter().enumerate() {
                if text.len() < MIN_BLOCK_BYTES && eligible(text) {
                    active[i] = text;
                } else {
                    counts[i] = PROOF_ENDS + 1;
                }
            }
            self.scan::<true, FULL>(&active[..rows.len()], |_, i, _, state, end| {
                let j = counts[i];
                counts[i] += 1;
                hits[i][j] = (state, end as u16);
                j + 1 == PROOF_ENDS
            });
            for (i, &count) in counts[..rows.len()].iter().enumerate() {
                if count != 0 {
                    let row = hits[i].get(..count).map(|ends| RowEvidence {
                        dfa: self.dfa,
                        text: rows[i],
                        ends,
                    });
                    deliver(tile * TILE + i, row);
                }
            }
        }
    }

    // Each head implies the same suffix chain wherever it occurs.
    // Collect heads by row so lane refills need no resets.
    pub(crate) fn visit_heads<const N: usize>(
        &self,
        texts: &[&str],
        mut emit: impl FnMut(usize, usize),
    ) {
        debug_assert!((1..=u64::BITS as usize).contains(&self.dfa.patterns_len()));
        let mut heads = [0u64; N];
        let full = u64::MAX >> (u64::BITS as usize - self.dfa.patterns_len());
        self.scan::<true, FULL>(texts, |_, row, dfa, state, _| {
            heads[row] |= 1u64 << dfa.longest(state);
            heads[row] == full
        });
        for (row, mut pending) in heads[..texts.len()].iter().copied().enumerate() {
            let mut seen = 0u64;
            while pending != 0 {
                for id in self.dfa.suffixes(pending.trailing_zeros()) {
                    if seen & (1 << id) != 0 {
                        break;
                    }
                    seen |= 1 << id;
                    emit(row, id);
                }
                pending &= !seen;
            }
        }
    }

    // Retire a document when the visitor has collected all its patterns.
    pub(crate) fn visit(
        &self,
        texts: &[&str],
        mut emit: impl FnMut(usize, usize, usize, usize, usize) -> BatchAction,
    ) {
        // Keep subscriber work out of the four dependent transition chains.
        // Inlining it can spill cursor states even when no lane matches.
        self.scan::<true, FULL>(
            texts,
            #[inline(never)]
            |lane, id, dfa, state, end| {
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
            },
        );
    }

    // Refill a lane when its document ends or its visitor retires it. A short
    // final group drains independently, preserving the state already consumed.
    // Isolate the four transition chains from the caller's live registers.
    #[inline(never)]
    fn scan<const ORDERED: bool, const CAP: usize>(
        &self,
        texts: &[&str],
        mut hit: impl FnMut(usize, usize, &Dfa, State, usize) -> bool,
    ) {
        let dfa = self.dfa;
        let end = |row: usize| {
            if CAP == FULL || texts[row].len() < MIN_VECTOR_ROW {
                texts[row].len()
            } else {
                CAP
            }
        };

        let mut pending = texts
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty() && (!ORDERED || s.len() < MIN_BLOCK_BYTES))
            .filter_map(|(id, text)| {
                if CAP != FULL {
                    return Some((id, &text.as_bytes()[..end(id)]));
                }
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
                    if !ORDERED && CAP == FULL {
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
                                && hit(j, ids[j], dfa, state, end(ids[j]) - bytes[j].len() + i + 1)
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
            // Give each lane a short prefix to finish early.
            const PROBE: usize = 4 * super::MAX_OVERLAP_PATTERN;
            let len = if ORDERED || CAP != FULL {
                len
            } else {
                len.min(PROBE)
            };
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
                                end(ids[lane]) - bytes[lane].len() + pos,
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
            // If a full probe ran between refills, finish longer rows
            // independently. The overlap for any live prefix lies within
            // this probe. Smaller rows retain their current cursor.
            // Budget the overlap of both sets of four windows against the
            // probe and 1/8 of a row before stride rounding.
            const WINDOWS: usize = 2 * 4;
            if !ORDERED && CAP == FULL && pos == PROBE && dfa.max_pattern_len() <= PROBE / WINDOWS {
                let minimum = (2 * PROBE).max(8 * WINDOWS * dfa.max_pattern_len());
                for lane in 0..4 {
                    if bytes[lane].len() >= minimum {
                        let row = ids[lane];
                        if let Some((state, end)) = dfa.witness_middle(bytes[lane], pos) {
                            hit(
                                lane,
                                row,
                                dfa,
                                state,
                                texts[row].len() - bytes[lane].len() + end,
                            );
                        }
                        bytes[lane] = &[];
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
