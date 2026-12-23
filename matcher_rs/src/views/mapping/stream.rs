use std::ops::ControlFlow;

use super::{DELETE, NORMALIZE, Transform};
use aho_corasick::{Anchored, automaton::Automaton, dfa::DFA};

impl Transform {
    // Only ASCII literals participate. An unmapped non-ASCII scalar
    // breaks every prefix, while a deletion preserves the entire state.
    pub(crate) fn scan_dfa<const FIRST: bool>(
        self,
        dfa: &DFA,
        text: &str,
        mut hit: impl FnMut(usize, &str, usize, usize) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let initial = dfa.start_state(Anchored::No).expect("unanchored DFA");
        let mut state = initial;
        let stage = if self == Self::DELETE {
            &DELETE
        } else {
            &NORMALIZE
        };
        let mut limit = usize::MAX;
        let mut emitted = 0;
        let mut chars = text.chars();
        while let Some(ch) = chars.next() {
            if FIRST && emitted >= limit {
                break;
            }
            let end = text.len() - chars.as_str().len();
            let mut consume = |byte, skip| {
                emitted += 1;
                state = dfa.next_state(Anchored::No, state, byte);
                if dfa.is_match(state) {
                    // Any future contender must start no later than this
                    // scalar. Finish its entire expansion before counting.
                    if FIRST && limit == usize::MAX {
                        limit = emitted + skip + dfa.max_pattern_len();
                    }
                    for m in 0..dfa.match_len(state) {
                        let id = dfa.match_pattern(state, m);
                        hit(id.as_usize(), &text[..end], skip, dfa.pattern_len(id))?;
                    }
                }
                ControlFlow::Continue(())
            };
            if ch.is_ascii() && self == Self::NORMALIZE {
                consume((ch as u8).to_ascii_lowercase(), 0)?;
            } else if super::scalar_mask(ch) & self.bits() != 0
                && let Some(value) = stage.replacement(ch)
            {
                for (i, byte) in value.bytes().enumerate() {
                    consume(byte, value.len() - i - 1)?;
                }
            } else if ch.is_ascii() {
                consume(ch as u8, 0)?;
            } else {
                state = initial;
                if limit != usize::MAX {
                    break;
                }
            }
        }
        ControlFlow::Continue(())
    }

    // Only ASCII literals reach this scan. Decode scalars without tracking
    // positions, and stop even within an expansion once all IDs are known.
    pub(crate) fn scan_normalize_ids<B>(
        dfa: &DFA,
        text: &str,
        mut hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let initial = dfa.start_state(Anchored::No).expect("unanchored DFA");
        let mut state = initial;
        for ch in text.chars() {
            let mut consume = |byte| {
                state = dfa.next_state(Anchored::No, state, byte);
                if dfa.is_match(state) {
                    for m in 0..dfa.match_len(state) {
                        hit(dfa.match_pattern(state, m).as_usize())?;
                    }
                }
                ControlFlow::Continue(())
            };
            if ch.is_ascii() {
                consume((ch as u8).to_ascii_lowercase())?;
            } else if super::scalar_mask(ch) & Self::NORMALIZE.bits() != 0
                && let Some(value) = NORMALIZE.replacement(ch)
            {
                for byte in value.bytes() {
                    consume(byte)?;
                }
            } else {
                state = initial;
            }
        }
        ControlFlow::Continue(())
    }

    // Each ASCII byte can advance two independent state chains. A deletion
    // stalls only its own chain. Non-ASCII substitutions belong to Normalize.
    pub(crate) fn scan_pair<const FIRST: bool, B>(
        delete: &DFA,
        normalize: &DFA,
        text: &str,
        mut hit: impl FnMut(Self, usize, &str, usize, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        const { assert!(DELETE.values.is_empty()) };
        let root_d = delete.start_state(Anchored::No).expect("unanchored DFA");
        let root_n = normalize.start_state(Anchored::No).expect("unanchored DFA");
        let (mut d, mut n) = (root_d, root_n);
        let mut remaining = usize::MAX;
        for (offset, ch) in text.char_indices() {
            let mask = super::scalar_mask(ch);
            let end = offset + ch.len_utf8();
            // After the first matching scalar, count only source scalars
            // that advance or reset both DFAs. Deletion gaps have no bound.
            if FIRST && remaining != usize::MAX {
                if remaining == 0 || (d == root_d && n == root_n) {
                    break;
                }
                if d == root_d || mask & Self::DELETE.bits() == 0 {
                    remaining -= 1;
                }
            }
            let mut report = |stage, dfa: &DFA, state, skip| {
                if FIRST && remaining == usize::MAX {
                    remaining = delete.max_pattern_len().max(normalize.max_pattern_len());
                }
                for m in 0..dfa.match_len(state) {
                    let id = dfa.match_pattern(state, m);
                    hit(
                        stage,
                        id.as_usize(),
                        &text[..end],
                        skip,
                        dfa.pattern_len(id),
                    )?;
                }
                ControlFlow::Continue(())
            };
            if ch.is_ascii() {
                let byte = ch as u8;
                let keep = mask & Self::DELETE.bits() == 0;
                n = normalize.next_state(Anchored::No, n, byte.to_ascii_lowercase());
                if keep {
                    d = delete.next_state(Anchored::No, d, byte);
                }
                if keep && delete.is_match(d) {
                    report(Self::DELETE, delete, d, 0)?;
                }
                if normalize.is_match(n) {
                    report(Self::NORMALIZE, normalize, n, 0)?;
                }
                continue;
            }
            if mask & Self::DELETE.bits() == 0 || DELETE.replacement(ch).is_none() {
                d = root_d;
            }
            if mask & Self::NORMALIZE.bits() != 0
                && let Some(value) = NORMALIZE.replacement(ch)
            {
                for (i, byte) in value.bytes().enumerate() {
                    n = normalize.next_state(Anchored::No, n, byte);
                    if normalize.is_match(n) {
                        report(Self::NORMALIZE, normalize, n, value.len() - i - 1)?;
                    }
                }
            } else {
                n = root_n;
            }
        }
        ControlFlow::Continue(())
    }
}
