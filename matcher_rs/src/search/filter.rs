//! Three-byte candidate filter for small packed dictionaries.
use std::ops::ControlFlow;

use super::{Hit, Index, Patterns, simd};

// Reject impossible starts in an ASCII-folded dictionary. The DFA
// still verifies the entire spelling from the first possible start.
pub(crate) struct FoldedStarts {
    backend: simd::Backend,
    tables: simd::Nibbles,
}

impl FoldedStarts {
    pub(crate) fn build(words: &[&str]) -> Option<Box<Self>> {
        if words.len() > 16 || words.iter().any(|w| w.len() < 3 || !w.is_ascii()) {
            return None;
        }
        let backend = simd::Backend::detect()?;
        let mut tables = [[[0; 16]; 2]; 3];
        for (i, word) in words.iter().enumerate() {
            let bit = 1 << (i % 8);
            for (row, &b) in tables.iter_mut().zip(word.as_bytes()) {
                row[0][usize::from(b & 15)] |= bit;
                row[1][usize::from(b.to_ascii_uppercase() >> 4)] |= bit;
                row[1][usize::from(b.to_ascii_lowercase() >> 4)] |= bit;
            }
        }
        Some(Box::new(Self { backend, tables }))
    }

    pub(crate) fn suffix<'a>(&self, text: &'a str) -> Option<&'a str> {
        // Even a collision has an ASCII high nibble at the first byte.
        // A completed scan leaves at most two bytes. Short inputs on
        // backends without partial loads still need the entire DFA scan.
        match self
            .backend
            .scan(&self.tables, text.as_bytes(), |i, _| ControlFlow::Break(i))
        {
            ControlFlow::Break(i) => Some(&text[i..]),
            ControlFlow::Continue(0) => Some(text),
            ControlFlow::Continue(_) => None,
        }
    }
}

pub(crate) struct Filter {
    pub(crate) index: Box<Index>,
    backend: simd::Backend,
    tables: simd::Triples,
    all: u64,
    pairs: u16,
}

impl Filter {
    pub(crate) fn build(words: &[&str], index: Box<Index>) -> Result<Box<Self>, Box<Index>> {
        // Each bucket represents at most two words. Wider buckets raised
        // verification cost above a four-lane DFA on ordinary prose.
        let Some((dfa, start)) = index.dense_index() else {
            return Err(index);
        };
        // A common prefix makes every candidate select every bucket.
        if matches!(start, super::Start::Shared(_)) {
            return Err(index);
        }
        // Two-byte keys reduce selectivity. Prefer independent DFA
        // lanes when that alternative is available.
        let min = if dfa.filtered() { 2 } else { 3 };
        if !(2..=16).contains(&words.len()) || words.iter().any(|s| !(min..=64).contains(&s.len()))
        {
            return Err(index);
        }
        let Some(backend) = simd::Backend::detect() else {
            return Err(index);
        };
        let mut tables = [[0u8; 64]; 3];
        let mut pairs = 0u16;
        for (id, word) in words.iter().enumerate() {
            if word.len() == 2 {
                pairs |= 1 << id;
                for mask in &mut tables[2] {
                    *mask |= 1 << (id % 8);
                }
            }
            for (i, (table, &b)) in tables.iter_mut().zip(word.as_bytes()).enumerate() {
                let bit = 1 << (id % 8);
                if i != 0 && backend.rows() == 64 {
                    table[usize::from(b & 63)] |= bit;
                } else {
                    table[usize::from(b & 15)] |= bit;
                    table[16 + usize::from(b >> 4)] |= bit;
                }
            }
        }
        Ok(Box::new(Self {
            index,
            backend,
            tables,
            all: (1 << words.len()) - 1,
            pairs,
        }))
    }

    // A scalar tail may still match after the vector probes.
    pub(crate) fn clear_vector_blocks(&self, bytes: &[u8]) -> bool {
        self.backend
            .scan(&self.tables, bytes, |_, _| ControlFlow::Break(()))
            .is_continue()
    }

    #[inline(never)]
    pub(crate) fn any(&self, patterns: Patterns<'_>, text: &str) -> Option<usize> {
        match self.scan(patterns, text, true, |hit| ControlFlow::Break(hit.pattern)) {
            ControlFlow::Break(pattern) => Some(pattern),
            ControlFlow::Continue((_, 0)) => None,
            ControlFlow::Continue((start, _)) => self.index.plain_any(&text[start..]),
        }
    }

    #[inline(never)]
    pub(crate) fn first(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
        match self.scan(patterns, text, false, ControlFlow::Break) {
            ControlFlow::Break(hit) => Some(hit),
            ControlFlow::Continue((_, 0)) => None,
            ControlFlow::Continue((base, _)) => self
                .index
                .plain_first(&text[base..])
                .map(|h| Hit::new(h.start + base, h.end + base, h.pattern)),
        }
    }

    #[inline(never)]
    pub(crate) fn visit(&self, patterns: Patterns<'_>, text: &str, mut emit: impl FnMut(Hit)) {
        let ControlFlow::Continue((base, mut missing)) =
            self.scan::<()>(patterns, text, false, |h| {
                emit(h);
                ControlFlow::Continue(())
            })
        else {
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

    // Return the first untested start for the DFA if the filter cannot
    // cover an input or too many candidates require verification.
    fn scan<B>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        witness: bool,
        mut hit: impl FnMut(Hit) -> ControlFlow<B>,
    ) -> ControlFlow<B, (usize, u64)> {
        let (_, start) = self.index.dense_index().expect("filter requires a DFA");
        let Some(base) = start.offset(text) else {
            return ControlFlow::Continue((text.len(), 0));
        };
        let mut missing = self.all;
        let bytes = &text.as_bytes()[base..];
        let mut attempts = 0;
        let result = self.backend.scan(&self.tables, bytes, |start, flags| {
            // IDs follow lexical order. At one start, shorter matches win.
            let mut ids = (u64::from(flags) * 0x0101_0101_0101_0101) & missing;
            while ids != 0 {
                let id = ids.trailing_zeros() as usize;
                ids &= ids - 1;
                let word = &patterns.text.as_bytes()[patterns.range(id)];
                if bytes[start..].starts_with(word) {
                    if let ControlFlow::Break(value) =
                        hit(Hit::new(base + start, base + start + word.len(), id))
                    {
                        return ControlFlow::Break(Err(value));
                    }
                    missing &= !(1 << id);
                    if missing == 0 {
                        return ControlFlow::Break(Ok(bytes.len()));
                    }
                }
                attempts = if witness {
                    attempts.max(start) + 12
                } else {
                    attempts + 1
                };
            }
            // For witnesses, charge twelve bytes to each false candidate
            // and fall back after two outstanding checks. The ordered
            // fallback costs more and earns credit across the full scan.
            if attempts > (if witness { start + 24 } else { 8 + start / 8 }) {
                return ControlFlow::Break(Ok(start + 1));
            }
            ControlFlow::Continue(())
        });
        let pos = match result {
            ControlFlow::Break(Err(value)) => return ControlFlow::Break(value),
            // The final vector covers every three-byte start. Only a
            // two-byte spelling can begin at the next unchecked offset.
            ControlFlow::Continue(pos) if pos != 0 => {
                missing &= u64::from(self.pairs);
                pos
            }
            ControlFlow::Break(Ok(pos)) | ControlFlow::Continue(pos) => pos,
        };
        ControlFlow::Continue((text.ceil_char_boundary(base + pos), missing))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/filter.rs"]
mod tests;
