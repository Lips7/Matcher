//! Three-byte candidate filter for small packed dictionaries.
use std::ops::ControlFlow;

use super::{Hit, Index, Patterns, simd};

pub(crate) struct Filter {
    pub(crate) index: Box<Index>,
    backend: simd::Backend,
    tables: simd::Nibbles,
    all: u64,
}

impl Filter {
    pub(crate) fn build(words: &[&str], index: Box<Index>) -> Result<Box<Self>, Box<Index>> {
        // Each bucket represents at most two words. Wider buckets raised
        // verification cost above a four-lane DFA on ordinary prose.
        if !(2..=16).contains(&words.len())
            || words.iter().any(|s| !(3..=64).contains(&s.len()))
            || index.unfiltered_dfa().is_none()
        {
            return Err(index);
        }
        let Some(backend) = simd::Backend::detect() else {
            return Err(index);
        };
        let mut tables = [[[0; 16]; 2]; 3];
        for (id, word) in words.iter().enumerate() {
            for (table, &b) in tables.iter_mut().zip(word.as_bytes()) {
                table[0][usize::from(b & 15)] |= 1 << (id % 8);
                table[1][usize::from(b >> 4)] |= 1 << (id % 8);
            }
        }
        Ok(Box::new(Self {
            index,
            backend,
            tables,
            all: (1 << words.len()) - 1,
        }))
    }

    // Only complete SIMD blocks are probed. A scalar tail may still match.
    pub(crate) fn clear_vector_blocks(&self, bytes: &[u8]) -> bool {
        self.backend
            .scan(&self.tables, bytes, |_, _| ControlFlow::Break(()))
            .is_continue()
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

    #[inline]
    pub(crate) fn any<const PROBED: bool>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
    ) -> Option<usize> {
        if !PROBED {
            if text.len() < 64 {
                return self.index.plain_first(text).map(|h| h.pattern);
            }
            if let Some(id) = self.index.probe_any(text) {
                return Some(id);
            }
        }
        self.any_tail(patterns, text)
    }

    #[inline(never)]
    fn any_tail(&self, patterns: Patterns<'_>, text: &str) -> Option<usize> {
        match self.scan(patterns, text, true, |hit| ControlFlow::Break(hit.pattern)) {
            ControlFlow::Break(pattern) => Some(pattern),
            ControlFlow::Continue((_, 0)) => None,
            ControlFlow::Continue((start, _)) => self.index.plain_any(&text[start..]),
        }
    }

    #[inline(never)]
    fn tail(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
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

    // Process only complete vectors. Return the first untested start for
    // the DFA, including when repeated false positives make it cheaper.
    fn scan<B>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        witness: bool,
        mut hit: impl FnMut(Hit) -> ControlFlow<B>,
    ) -> ControlFlow<B, (usize, u64)> {
        if text.len() < 64 {
            return ControlFlow::Continue((0, self.all));
        }
        let mut missing = self.all;
        let bytes = text.as_bytes();
        let mut attempts = 0;
        let result = self.backend.scan(&self.tables, bytes, |start, flags| {
            // IDs follow lexical order. At one start, shorter matches win.
            let mut ids = (u64::from(flags) * 0x0101_0101_0101_0101) & missing;
            while ids != 0 {
                let id = ids.trailing_zeros() as usize;
                ids &= ids - 1;
                let word = &patterns.text.as_bytes()[patterns.range(id)];
                if bytes[start..].starts_with(word) {
                    if let ControlFlow::Break(value) = hit(Hit::new(start, start + word.len(), id))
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
            // The final vector covers every three-byte start. Only an
            // early stop or a row too short for one vector needs the DFA.
            ControlFlow::Continue(pos) if pos != 0 => {
                return ControlFlow::Continue((bytes.len(), 0));
            }
            ControlFlow::Break(Ok(pos)) | ControlFlow::Continue(pos) => pos,
        };
        ControlFlow::Continue((text.ceil_char_boundary(pos), missing))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/filter.rs"]
mod tests;
