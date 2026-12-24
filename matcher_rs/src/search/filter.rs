//! Three-byte candidate filter for small packed dictionaries.
use std::ops::ControlFlow;

use super::{Hit, Index, Patterns};

pub(crate) struct Filter {
    pub(crate) index: Box<Index>,
    tables: [[[u8; 16]; 2]; 3],
    all: u64,
}

impl Filter {
    pub(crate) fn build(words: &[&str], index: Box<Index>) -> Result<Box<Self>, Box<Index>> {
        // Each bucket represents at most two words. Wider buckets raised
        // verification cost above a four-lane DFA on ordinary prose.
        if !cfg!(all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        )) || !(2..=16).contains(&words.len())
            || words.iter().any(|s| !(3..=64).contains(&s.len()))
            || !index.dfa().is_some_and(|dfa| !dfa.filtered())
        {
            return Err(index);
        }
        let mut tables = [[[0; 16]; 2]; 3];
        for (id, word) in words.iter().enumerate() {
            for (table, &b) in tables.iter_mut().zip(word.as_bytes()) {
                table[0][usize::from(b & 15)] |= 1 << (id % 8);
                table[1][usize::from(b >> 4)] |= 1 << (id % 8);
            }
        }
        Ok(Box::new(Self {
            index,
            tables,
            all: (1 << words.len()) - 1,
        }))
    }

    #[inline]
    pub(crate) fn first(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
        let index = &self.index;
        if text.len() < 64 {
            return index.plain_first(text);
        }
        let Some(dfa) = index.dfa() else {
            return index.plain_first(text);
        };
        if let Some((s, end)) = dfa.probe(&text.as_bytes()[..16]) {
            return Some(dfa.refine(text.as_bytes(), s, end));
        }
        self.tail(patterns, text)
    }

    #[inline(never)]
    fn tail(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
        match self.scan(patterns, text, ControlFlow::Break) {
            ControlFlow::Break(hit) => Some(hit),
            ControlFlow::Continue((base, _)) => self
                .index
                .plain_first(&text[base..])
                .map(|h| Hit::new(h.start + base, h.end + base, h.pattern)),
        }
    }

    #[inline(never)]
    pub(crate) fn visit(&self, patterns: Patterns<'_>, text: &str, mut emit: impl FnMut(Hit)) {
        let ControlFlow::Continue((base, mut missing)) = self.scan::<()>(patterns, text, |h| {
            emit(h);
            ControlFlow::Continue(())
        }) else {
            return;
        };
        if missing == 0 {
            return;
        }
        let _ = self.index.exhaustive(&text[base..], |id, span| {
            if missing & (1 << id) != 0 {
                missing &= !(1 << id);
                emit(Hit::new(base + span.start, base + span.end, id));
                if missing == 0 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
    }

    // Process only complete vectors. Return the first untested start for
    // the DFA, including when repeated false positives make it cheaper.
    fn scan<B>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        mut hit: impl FnMut(Hit) -> ControlFlow<B>,
    ) -> ControlFlow<B, (usize, u64)> {
        if text.len() < 64 {
            return ControlFlow::Continue((0, self.all));
        }
        let mut missing = self.all;
        let bytes = text.as_bytes();
        let mut pos = 0;
        let mut attempts = 0;
        while pos + 18 <= bytes.len() {
            let mut bits = self.candidates(&bytes[pos..pos + 18]);
            while bits != 0 {
                let lane = bits.trailing_zeros() as usize / 8;
                let flags = (bits >> (8 * lane)) as u8;
                bits &= !(255u128 << (8 * lane));
                let start = pos + lane;
                // Pattern IDs follow lexical order. At a fixed start a
                // shorter match therefore wins before any extension.
                let mut ids = (u64::from(flags) * 0x0101_0101_0101_0101) & missing;
                while ids != 0 {
                    let id = ids.trailing_zeros() as usize;
                    ids &= ids - 1;
                    let word = &patterns.text.as_bytes()[patterns.range(id)];
                    if bytes[start..].starts_with(word) {
                        hit(Hit::new(start, start + word.len(), id))?;
                        missing &= !(1 << id);
                        if missing == 0 {
                            return ControlFlow::Continue((bytes.len(), 0));
                        }
                    }
                    attempts += 1;
                }
            }
            pos += 16;
            // Amortize the initial eight probes. Once verification exceeds
            // two candidates per vector, resume with the bounded DFA scan.
            if attempts > 8 + pos / 8 {
                break;
            }
        }
        // A continuation byte cannot begin a valid literal.
        ControlFlow::Continue((text.ceil_char_boundary(pos), missing))
    }

    // Intersect low/high nibble membership for three consecutive bytes.
    // A set bit is only a candidate; verification above is mandatory.
    #[cfg(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    ))]
    #[inline(always)]
    fn candidates(&self, bytes: &[u8]) -> u128 {
        use std::arch::aarch64::*;
        assert!(bytes.len() >= 18);
        // SAFETY: each table has 16 bytes and the last 16-byte input
        // starts at offset two. NEON is enabled on this target.
        unsafe {
            let mut flags = vdupq_n_u8(255);
            for (j, [low, high]) in self.tables.iter().enumerate() {
                let x = vld1q_u8(bytes.as_ptr().add(j));
                let lo = vqtbl1q_u8(vld1q_u8(low.as_ptr()), vandq_u8(x, vdupq_n_u8(15)));
                let hi = vqtbl1q_u8(vld1q_u8(high.as_ptr()), vshrq_n_u8::<4>(x));
                flags = vandq_u8(flags, vandq_u8(lo, hi));
            }
            if vmaxvq_u8(flags) == 0 {
                return 0;
            }
            std::mem::transmute::<uint8x16_t, u128>(flags)
        }
    }

    #[cfg(not(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    )))]
    fn candidates(&self, bytes: &[u8]) -> u128 {
        u128::from_le_bytes(std::array::from_fn(|i| {
            self.tables
                .iter()
                .zip(&bytes[i..])
                .fold(255, |mask, ([lo, hi], &b)| {
                    mask & lo[usize::from(b & 15)] & hi[usize::from(b >> 4)]
                })
        }))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/filter.rs"]
mod tests;
