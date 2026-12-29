//! Independent prefix probes for expressions and packed literals.
use std::ops::{ControlFlow, Range};

use super::{
    Index,
    simd::{self, Probe},
};

// A bit identifies a subset of spellings. Every pair of selected
// bytes must admit that bit in both directions. The caller still checks
// every matching prefix against its complete spelling.
struct PairTables([[u8; 64]; 12]);

impl PairTables {
    fn build(backend: simd::Backend, symbols: impl Iterator<Item = [u8; 4]>) -> Self {
        let rows = backend.rows();
        let mul = backend.multiplier();
        let mut tables = [[0u8; 64]; 12];
        let mut loads = [0i32; 8];
        for [a, b, c, d] in symbols {
            let indices = [
                (a, b),
                (b, c),
                (c, a),
                (c, d),
                (d, b),
                (d, a),
                (b, a),
                (c, b),
                (a, c),
                (d, c),
                (b, d),
                (a, d),
            ]
            .map(|(x, y)| usize::from(x.wrapping_add(y.wrapping_mul(mul))) & (rows - 1));
            // Reuse occupied rows when possible. Balance the eight
            // buckets by charging one matching pair for six extra words.
            let best = (0..8)
                .max_by_key(|&i| {
                    let matches = tables
                        .iter()
                        .zip(indices)
                        .filter(|(t, k)| t[*k] & (1 << i) != 0)
                        .count() as i32;
                    matches * 6 - loads[i]
                })
                .unwrap();
            loads[best] += 1;
            for (t, k) in tables.iter_mut().zip(indices) {
                t[k] |= 1 << best;
            }
        }
        Self(tables)
    }

    #[inline(always)]
    fn candidates<V: simd::Block>(&self, [a, b, c, d]: [V; 4]) -> V {
        let t = &self.0;
        let x = a.pair(b, &t[0]).and(b.pair(c, &t[1])).and(c.pair(a, &t[2]));
        let y = c.pair(d, &t[3]).and(d.pair(b, &t[4])).and(d.pair(a, &t[5]));
        // A symmetric hash maps each reversed pair to exactly the
        // same row and bit as its forward pair, including collisions.
        if V::PAIR_MULTIPLIER == 1 {
            return x.and(y);
        }
        let z = b.pair(a, &t[6]).and(c.pair(b, &t[7])).and(a.pair(c, &t[8]));
        let w = d
            .pair(c, &t[9])
            .and(b.pair(d, &t[10]))
            .and(a.pair(d, &t[11]));
        x.and(y).and(z.and(w))
    }
}

// Clear bit five before hashing so ASCII case variants survive. This
// can conflate unrelated punctuation and UTF-8 bytes.
struct FoldedPairs(PairTables);

impl Probe for FoldedPairs {
    const EXTRA: usize = 3;
    #[inline(always)]
    fn candidates<V: simd::Block>(&self, load: impl Fn(usize) -> V) -> V {
        let clear = V::load(&[!32; 64]);
        self.0
            .candidates([load(0), load(1), load(2), load(3)].map(|v| v.and(clear)))
    }
}

// Two three-byte UTF-8 scalars have four continuation bytes. These
// carry six payload bits each, while their lead bytes share a nibble.
pub(super) struct Continuations {
    backend: simd::Backend,
    tables: PairTables,
}

impl Probe for Continuations {
    const EXTRA: usize = 5;
    #[inline(always)]
    fn candidates<V: simd::Block>(&self, load: impl Fn(usize) -> V) -> V {
        self.tables.candidates([load(1), load(2), load(4), load(5)])
    }
}

impl Continuations {
    pub(super) fn build(words: &[&str]) -> Option<Box<Self>> {
        let backend = simd::Backend::detect()?;
        // Narrow tables cannot distinguish all 64 continuation values.
        if backend.rows() != 64 || words.len() > 8 * backend.rows() {
            return None;
        }
        let tables = PairTables::build(
            backend,
            words.iter().map(|word| {
                let b = word.as_bytes();
                [b[1], b[2], b[4], b[5]]
            }),
        );
        Some(Box::new(Self { backend, tables }))
    }

    // Return the first unchecked start for scalar completion. The
    // ordinary prefix scan accepts byte offsets, even inside a scalar.
    #[inline]
    pub(super) fn scan<B>(
        &self,
        bytes: &[u8],
        mut hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B, usize> {
        let mut work = 0;
        match self.backend.scan(self, bytes, |at, _| {
            if work > 6 + at / 12 {
                return ControlFlow::Break(Err(at));
            }
            work += 1;
            hit(at).map_break(Ok)
        }) {
            ControlFlow::Continue(end) | ControlFlow::Break(Err(end)) => ControlFlow::Continue(end),
            ControlFlow::Break(Ok(value)) => ControlFlow::Break(value),
        }
    }
}

const SLOTS: usize = 1 << 12;
pub(crate) struct Quads {
    backend: simd::Backend,
    filter: FoldedPairs,
    heads: Box<[u16; SLOTS]>,
    entries: Vec<Entry>,
    folded: bool,
}

struct Entry {
    word: Box<[u8]>,
    next: u16,
}

#[inline]
fn hash(bytes: &[u8]) -> usize {
    let key = u32::from_le_bytes(*bytes.first_chunk().unwrap()) | 0x2020_2020;
    (key.wrapping_mul(0x9e37_79b1) >> 20) as usize
}

impl Quads {
    pub(crate) fn build(words: &[&str], folded: bool) -> Option<Box<Self>> {
        Self::with_backend(words, folded, simd::Backend::detect()?)
    }

    fn with_backend(words: &[&str], folded: bool, backend: simd::Backend) -> Option<Box<Self>> {
        let rows = backend.rows();
        // Narrow tables have less room per bucket. In particular the
        // AVX2 sum is symmetric, yielding only six different tests.
        let capacity = if rows == 64 { 8 * rows } else { 3 * rows };
        if !(16..=capacity).contains(&words.len())
            || !words.iter().all(|w| (4..=64).contains(&w.len()))
            || !words.iter().any(|w| w.as_bytes()[0].is_ascii())
        {
            return None;
        }
        let mut occupancy = [0u8; SLOTS];
        let mut heads = Box::new([0u16; SLOTS]);
        let mut entries = Vec::with_capacity(words.len());
        for (id, &word) in words.iter().enumerate() {
            let slot = hash(word.as_bytes());
            if occupancy[slot] >= 16 {
                return None;
            }
            occupancy[slot] += 1;
            entries.push(Entry {
                next: std::mem::replace(&mut heads[slot], (id + 1) as u16),
                word: word.as_bytes().into(),
            });
        }
        Some(Box::new(Self {
            backend,
            filter: FoldedPairs(PairTables::build(
                backend,
                words
                    .iter()
                    .map(|word| word.as_bytes().first_chunk().unwrap().map(|x| x & !32)),
            )),
            heads,
            entries,
            folded,
        }))
    }

    // Full blocks can amortize the six-lane DFA. Keep probing when
    // the number of prefixes is at most a quarter of the available
    // bucket bits per table. Dense runs still resume on the DFA.
    pub(crate) fn sparse(&self) -> bool {
        self.entries.len() <= self.backend.rows() * 2
    }

    #[inline(never)]
    pub(crate) fn visit<B>(
        &self,
        index: &Index,
        text: &str,
        early: bool,
        hit: &mut dyn FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let bytes = text.as_bytes();
        let check = |at: usize, hit: &mut dyn FnMut(usize, Range<usize>) -> ControlFlow<B>| {
            let rest = &bytes[at..];
            let mut n = self.heads[hash(rest)];
            while n != 0 {
                let id = usize::from(n - 1);
                let entry = &self.entries[id];
                let word = &*entry.word;
                // A valid UTF-8 spelling can never start on a continuation byte.
                if let Some(prefix) = rest.get(..word.len())
                    && if self.folded {
                        prefix.eq_ignore_ascii_case(word)
                    } else {
                        prefix == word
                    }
                {
                    hit(id, at..at + word.len())?;
                }
                n = entry.next;
            }
            ControlFlow::Continue(())
        };
        // Stop at the first unvisited start if candidates are too dense.
        // Counts retain earlier hits. The ordinary scanner resumes on a
        // scalar boundary and offsets all reports back to this view.
        let mut work = 0usize;
        let result = self.backend.scan(&self.filter, bytes, |i, _| {
            if work > 6 + i / 12 {
                return ControlFlow::Break(Err(i));
            }
            work += 1;
            check(i, hit).map_break(Ok)
        });
        match result {
            ControlFlow::Break(Ok(value)) => return ControlFlow::Break(value),
            ControlFlow::Break(Err(start)) => {
                let base = text.ceil_char_boundary(start);
                return index.evidence(&text[base..], early, |id, r| {
                    hit(id, base + r.start..base + r.end)
                });
            }
            ControlFlow::Continue(start) => {
                for i in start..bytes.len().saturating_sub(3) {
                    check(i, hit)?;
                }
            }
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/quads.rs"]
mod tests;
