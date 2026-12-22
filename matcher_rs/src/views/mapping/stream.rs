use super::{DELETE, NORMALIZE, Transform};
use aho_corasick::{Anchored, automaton::Automaton, dfa::DFA};

impl Transform {
    // Only ASCII literals participate. An unmapped non-ASCII scalar
    // breaks every prefix, while a deletion preserves the entire state.
    pub(crate) fn scan_dfa<const FIRST: bool>(
        self,
        dfa: &DFA,
        text: &str,
        hit: &mut dyn FnMut(usize, &str, usize, usize),
    ) {
        let initial = dfa.start_state(Anchored::No).expect("unanchored DFA");
        let mut state = initial;
        let stage = if self == Self::DELETE {
            &DELETE
        } else {
            &NORMALIZE
        };
        let mut limit = usize::MAX;
        let mut emitted = 0;
        for (offset, ch) in text.char_indices() {
            if emitted >= limit {
                break;
            }
            let end = offset + ch.len_utf8();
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
                        hit(id.as_usize(), &text[..end], skip, dfa.pattern_len(id));
                    }
                }
            };
            if ch.is_ascii() && self == Self::NORMALIZE {
                consume((ch as u8).to_ascii_lowercase(), 0);
            } else if super::scalar_mask(ch) & self.bits() != 0
                && let Some(value) = stage.replacement(ch)
            {
                for (i, byte) in value.bytes().enumerate() {
                    consume(byte, value.len() - i - 1);
                }
            } else if ch.is_ascii() {
                consume(ch as u8, 0);
            } else {
                state = initial;
                if limit != usize::MAX {
                    break;
                }
            }
        }
    }
}
