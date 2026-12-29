//! A negative three-byte probe certifies that normalization cannot
//! contribute a character to this stable prefix dictionary.
use super::simd;
use std::ops::ControlFlow;

pub(crate) struct Impact {
    backend: simd::Backend,
    tables: simd::Nibbles,
    empty: bool,
}

impl Impact {
    // The caller requires nonempty replacements, stable spellings and
    // no transformed guards. A disjoint replacement resets all words.
    pub(super) fn build(text: &str) -> Option<Box<Self>> {
        // Keep the ordinary preflight on the narrower backends.
        let backend = simd::Backend::detect().filter(|b| b.rows() >= 32)?;
        let mut alphabet = vec![0u64; 1024];
        for c in text.chars() {
            *alphabet.get_mut(c as usize / 64)? |= 1 << (c as usize % 64);
        }
        let present = |c: char| {
            alphabet
                .get(c as usize / 64)
                .is_some_and(|word| word & (1 << (c as usize % 64)) != 0)
        };
        let mut keys = Vec::new();
        for (c, value) in crate::views::normalization_keys() {
            if value.chars().any(present) {
                // A four-byte source key may overmatch on its first three
                // bytes. Shorter than three requires the ordinary preflight.
                let mut buf = [0; 4];
                keys.push(*c.encode_utf8(&mut buf).as_bytes().first_chunk::<3>()?);
            }
        }
        // Reserve one bit per lead. Use spare bits on singleton pairs so
        // that a rare key need not admit an entire 64-character region.
        let leads = || keys.chunk_by(|a, b| a[0] == b[0]);
        let mut next = leads().count();
        let mut tables = [[[0; 16]; 2]; 3];
        for (i, group) in leads().enumerate() {
            let shared = 1u8.checked_shl(i as u32)?;
            for pair in group.chunk_by(|a, b| a[1] == b[1]) {
                let bit = if pair.len() == 1 && next < 8 {
                    next += 1;
                    1 << (next - 1)
                } else {
                    shared
                };
                for key in pair {
                    for (row, &b) in tables.iter_mut().zip(key) {
                        row[0][usize::from(b & 15)] |= bit;
                        row[1][usize::from(b >> 4)] |= bit;
                    }
                }
            }
        }
        Some(Box::new(Self {
            backend,
            tables,
            empty: keys.is_empty(),
        }))
    }

    pub(crate) fn clear(&self, text: &str) -> bool {
        if self.empty {
            return true;
        }
        if text.len() < 128 {
            return false;
        }
        // The first possible key sends the entire source to projection.
        // A partial scan cannot rule out a later key. Each admitted key
        // has three bytes, so the final two starts cannot contribute.
        let done = self
            .backend
            .scan(&self.tables, text.as_bytes(), |_, _| ControlFlow::Break(()));
        matches!(done, ControlFlow::Continue(end) if end == text.len() - 2)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/impact.rs"]
mod tests;
