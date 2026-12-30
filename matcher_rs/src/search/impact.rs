//! Three-byte probes for input scalars and their normalization preimages.
use super::simd;
use std::ops::ControlFlow;

pub(crate) struct Impact {
    backend: simd::Backend,
    tables: simd::Nibbles,
    empty: bool,
    pub(crate) clustered: bool,
}

impl Impact {
    pub(crate) const MIN_CHECK_BYTES: usize = 128;

    pub(super) fn literal_backend() -> Option<simd::Backend> {
        simd::Backend::detect().filter(|b| b.rows() >= 32)
    }

    // The caller requires nonempty replacements, stable spellings and
    // no transformed guards. A disjoint replacement resets all words.
    pub(super) fn build(text: &str) -> Option<Box<Self>> {
        // Keep the ordinary preflight on the narrower backends.
        let backend = Self::literal_backend()?;
        Self::compile(backend, text.chars(), false)
    }

    // A match must begin at an initial or within an edit that emits one.
    // An edit elsewhere in the word is handled by the scalar scan.
    pub(crate) fn starts(words: &[&str]) -> Option<Box<Self>> {
        let backend = simd::Backend::detect()?;
        Self::compile(backend, words.iter().filter_map(|w| w.chars().next()), true)
    }

    fn compile(
        backend: simd::Backend,
        symbols: impl Iterator<Item = char>,
        include_symbols: bool,
    ) -> Option<Box<Self>> {
        let mut alphabet = vec![0u64; 1024];
        let mut keys = Vec::new();
        for c in symbols {
            *alphabet.get_mut(c as usize / 64)? |= 1 << (c as usize % 64);
            if include_symbols {
                keys.push(*c.encode_utf8(&mut [0; 4]).as_bytes().first_chunk::<3>()?);
            }
        }
        let present = |c: char| {
            alphabet
                .get(c as usize / 64)
                .is_some_and(|word| word & (1 << (c as usize % 64)) != 0)
        };
        for (c, value) in crate::views::normalization_keys() {
            if value.chars().any(present) {
                // A four-byte source key may overmatch on its first three
                // bytes. Shorter than three requires the ordinary preflight.
                let mut buf = [0; 4];
                keys.push(*c.encode_utf8(&mut buf).as_bytes().first_chunk::<3>()?);
            }
        }
        if include_symbols {
            keys.sort_unstable();
            keys.dedup();
        }
        // Reserve one bit per lead. Use spare bits on singleton pairs so
        // that a rare key need not admit an entire 64-character region.
        let leads = || keys.chunk_by(|a, b| a[0] == b[0]);
        let mut next = leads().count();
        let clustered = next > 8;
        if clustered && !include_symbols {
            return None;
        }
        let mut tables = [[[0; 16]; 2]; 3];
        for (i, group) in leads().enumerate() {
            // Extra leads may share a bit. False positives still begin
            // on a UTF-8 boundary and are verified against the trie.
            let shared = 1u8 << (i % 8);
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
        if clustered {
            // Estimate table density before enabling a shared bit.
            // Each bit admits the Cartesian product of its six nibbles.
            // Retain at most one lead byte's worth of combinations.
            // The runtime check still handles skewed text.
            const MAX_TRIPLES: usize = 64 * 64;
            let volume: usize = (0..8)
                .map(|bit| {
                    tables
                        .iter()
                        .flatten()
                        .map(|row| row.iter().filter(|&&value| value & (1 << bit) != 0).count())
                        .product::<usize>()
                })
                .sum();
            if volume > MAX_TRIPLES {
                return None;
            }
        }
        Some(Box::new(Self {
            backend,
            tables,
            empty: keys.is_empty(),
            clustered,
        }))
    }

    // Every key begins with a UTF-8 lead byte in E0..F4. Even a
    // collision has high nibble E or F, so a candidate starts a scalar.
    pub(crate) fn skip(&self, text: &str, accept: impl Fn(&str) -> bool) -> usize {
        let scan = self
            .backend
            .scan_sparse(&self.tables, text.as_bytes(), |i| {
                if accept(&text[i..]) {
                    ControlFlow::Break(i)
                } else {
                    ControlFlow::Continue(())
                }
            });
        match scan {
            ControlFlow::Break(Ok(start) | Err(start)) => start,
            // Short buffers can be entirely unprobed on narrow backends.
            ControlFlow::Continue(end) if end + 2 < text.len() => 0,
            ControlFlow::Continue(_) => text.len(),
        }
    }

    pub(crate) fn clear(&self, text: &str) -> bool {
        if self.empty {
            return true;
        }
        if text.len() < Self::MIN_CHECK_BYTES {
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
