use super::{DELETE, NORMALIZE, Transform};

/// Multi-pattern Shift-And. Each bit represents one byte of one literal.
/// The all-ones mask is reserved for deleted source bytes.
#[derive(Clone)]
pub(crate) struct Shift {
    pipeline: Transform,
    masks: [u64; 128],
    starts: u64,
    ends: u64,
    lengths: [u8; 64],
}

impl Shift {
    pub(crate) fn build(pipeline: Transform, words: &[&str]) -> Option<Box<Self>> {
        if !(pipeline == Transform::DELETE
            || (pipeline == Transform::NORMALIZE && crate::views::NORMALIZE_ASCII_FOLD_SAFE))
            || words.len() > 63
            || words.iter().map(|s| s.len()).sum::<usize>() > 63
            || !words.iter().all(|s| s.is_ascii())
        {
            return None;
        }
        let mut plan = Box::new(Self {
            pipeline,
            masks: [0; 128],
            starts: 0,
            ends: 0,
            lengths: [0; 64],
        });
        let mut bit = 1;
        for word in words {
            plan.starts |= bit;
            for byte in word.bytes() {
                plan.masks[byte as usize] |= bit;
                bit <<= 1;
            }
            plan.ends |= bit >> 1;
            plan.lengths[(bit >> 1).trailing_zeros() as usize] = word.len() as u8;
        }
        for byte in 0..128u8 {
            if pipeline == Transform::DELETE {
                if DELETE.replacement(byte as char) == Some("") {
                    plan.masks[byte as usize] = u64::MAX;
                }
            } else {
                plan.masks[byte as usize] = plan.masks[byte.to_ascii_lowercase() as usize];
            }
        }
        Some(plan)
    }

    // First-position queries use one plan. Exhaustive queries can feed
    // two independent plans from the same UTF-8 decoder.
    #[inline(never)]
    pub(crate) fn scan<const N: usize, T>(
        plans: [&Self; N],
        text: &str,
        first: bool,
        resolve: impl Fn(Transform, &str, usize, usize) -> T,
        hit: &mut dyn FnMut(usize, usize, T),
    ) {
        let mut states = [0u64; N];
        let mut remaining = plans.map(|p| p.ends);
        for (offset, ch) in text.char_indices() {
            let end = offset + ch.len_utf8();
            for (i, plan) in plans.iter().enumerate() {
                let stage = if plan.pipeline == Transform::DELETE {
                    &DELETE
                } else {
                    &NORMALIZE
                };
                let mut state = states[i];
                let mut pending = remaining[i];
                let mut consume = |mask: u64, skip: usize| {
                    // Starts are injected on every step, so a terminal bit
                    // can never cause a false prefix in the adjacent word.
                    let next = ((state << 1) | plan.starts) & mask;
                    state = if mask == u64::MAX { state } else { next };
                    // A fixed literal's later occurrences cannot improve its
                    // source range. Terminal bits are in dictionary index order.
                    let mut hits = state & pending;
                    if hits == 0 {
                        return;
                    }
                    pending &= !hits;
                    while hits != 0 {
                        let bit = hits.trailing_zeros();
                        let pattern = (plan.ends & ((1 << bit) - 1)).count_ones() as usize;
                        let len = plan.lengths[bit as usize] as usize;
                        hit(i, pattern, resolve(plan.pipeline, &text[..end], skip, len));
                        hits &= hits - 1;
                    }
                };
                if ch.is_ascii() {
                    consume(plan.masks[ch as usize], 0);
                } else if let Some(value) = stage.replacement(ch) {
                    for (i, byte) in value.bytes().enumerate() {
                        consume(
                            plan.masks.get(byte as usize).copied().unwrap_or(0),
                            value.len() - i - 1,
                        );
                    }
                } else {
                    state = 0;
                }
                states[i] = state;
                remaining[i] = pending;
            }
            // Finish the scalar before breaking ties. If no unfinished
            // prefix survives, the next hit must start on a later scalar.
            if remaining.iter().all(|&v| v == 0)
                || (N == 1
                    && first
                    && remaining[0] != plans[0].ends
                    && states[0] & !plans[0].ends == 0)
            {
                break;
            }
        }
    }
}
