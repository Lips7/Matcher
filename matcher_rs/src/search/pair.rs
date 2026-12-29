use super::simd;
use std::ops::ControlFlow;

pub(crate) struct PairFilter {
    backend: simd::Backend,
    masks: simd::Prefix,
    pairs: [u16; 4096],
}

// The last continuation bytes select the slot. Its tag keeps the
// remaining continuation bits and a checksum of the two leading bytes.
// Collisions must admit either prefix, including tags 0 and u16::MAX.
fn key(bytes: &[u8]) -> (usize, u16) {
    let slot = usize::from(bytes[2] & 63) * 64 + usize::from(bytes[5] & 63);
    let tag = (u16::from(bytes[1] & 63) << 10)
        | (u16::from(bytes[4] & 63) << 4)
        | u16::from((bytes[0] ^ bytes[3]) & 15);
    (slot, tag.max(1))
}

impl PairFilter {
    pub(super) fn build(literals: &[&str]) -> Option<Box<Self>> {
        // The byte masks lose selectivity for larger dictionaries.
        let backend = simd::Backend::detect()?;
        let rows = backend.rows();
        if literals.len() > rows * 16
            || !literals.iter().all(|s| {
                let b = s.as_bytes();
                b.len() >= 6 && b[0] & 0xf0 == 0xe0 && b[3] & 0xf0 == 0xe0
            })
        {
            return None;
        }
        let mut filter = Box::new(Self {
            backend,
            masks: [[0; 64]; 2],
            pairs: [0; 4096],
        });
        for s in literals {
            let b = s.as_bytes();
            filter.masks[0][usize::from(b[1]) & (rows - 1)] |= 1 << (b[5] & 7);
            filter.masks[1][usize::from(b[2]) & (rows - 1)] |= 1 << (b[4] & 7);
            let (slot, tag) = key(b);
            let prior = &mut filter.pairs[slot];
            *prior = if *prior == 0 || *prior == tag {
                tag
            } else {
                u16::MAX
            };
        }
        Some(filter)
    }

    // The two masks consult different continuation bytes. Reserve the
    // additional scan for at most one estimated candidate per 16 bytes.
    pub(super) fn selective(&self) -> bool {
        let rows = self.backend.rows();
        let bits = self.masks.map(|table| {
            table[..rows]
                .iter()
                .map(|b| b.count_ones() as usize)
                .sum::<usize>()
        });
        bits[0] * bits[1] * 16 <= (rows * 8).pow(2)
    }

    #[inline]
    fn possible(&self, b: &[u8]) -> bool {
        if b[0] & 0xf0 != 0xe0 || b[3] & 0xf0 != 0xe0 {
            return false;
        }
        let (slot, tag) = key(b);
        let saved = self.pairs[slot];
        saved == tag || saved == u16::MAX
    }

    #[inline]
    pub(super) fn offset(&self, text: &str) -> Option<usize> {
        let b = text.as_bytes();
        let tail = match self.backend.scan(&self.masks, b, |at, _| {
            if self.possible(&b[at..]) {
                ControlFlow::Break(at)
            } else {
                ControlFlow::Continue(())
            }
        }) {
            ControlFlow::Break(at) => return Some(at),
            ControlFlow::Continue(tail) => tail,
        };
        b[tail..]
            .windows(6)
            .position(|w| self.possible(w))
            .map(|j| tail + j)
    }
}
