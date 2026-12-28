//! One scan per query, with CPU selection outside the block loop.
//! The scanner owns complete blocks only. Callers verify candidates
//! and resume at the first unchecked start, including any short tail.
use std::ops::ControlFlow;

#[cfg(all(
    target_arch = "aarch64",
    target_feature = "neon",
    target_endian = "little"
))]
mod neon;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod wasm;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod x86;

#[cfg(any(
    target_arch = "x86",
    target_arch = "x86_64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
const BITS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];

pub(super) type Nibbles = [[[u8; 16]; 2]; 3];
type Table = [u8; 64];
pub(super) type Pairs = [Table; 5];
pub(super) type Prefix = [Table; 2];

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(super) use x86::Backend;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub(super) use fixed::Backend;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
mod fixed {
    use super::*;
    #[cfg(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    ))]
    use neon::Bytes;
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    use wasm::Bytes;
    #[cfg(not(any(
        all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        ),
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    type Bytes = scalar::Scalar<16>;

    #[derive(Clone, Copy)]
    pub(in crate::search) struct Backend(());

    impl Backend {
        pub(in crate::search) fn detect() -> Option<Self> {
            (Bytes::LANES > 1).then_some(Self(()))
        }

        pub(in crate::search) fn multiplier(self) -> u8 {
            MULTIPLIER
        }

        pub(in crate::search) fn rows(self) -> usize {
            if cfg!(target_arch = "aarch64") {
                64
            } else {
                16
            }
        }

        #[inline(always)]
        pub(in crate::search) fn scan<B>(
            self,
            probe: &impl Probe,
            bytes: &[u8],
            visit: impl FnMut(usize, u8) -> ControlFlow<B>,
        ) -> ControlFlow<B, usize> {
            scan::<Bytes, _, _>(probe, bytes, visit)
        }
    }
}

// Default pair hash. NEON can multiply-add directly. SSSE3, VBMI and
// Wasm use x - 3*y. AVX2 selects x + y for both table sizes.
pub(super) const MULTIPLIER: u8 = if cfg!(target_arch = "aarch64") {
    13
} else {
    (-3i8) as u8
};

pub(super) trait Block: Copy {
    const LANES: usize;
    fn load(bytes: &[u8]) -> Self;
    fn and(self, other: Self) -> Self;
    fn nibbles(self, tables: &[[u8; 16]; 2]) -> Self;
    fn pair(self, other: Self, table: &Table) -> Self;
    fn member(self, other: Self, table: &Table) -> Self;
    fn visit<B>(
        self,
        start: usize,
        visit: &mut impl FnMut(usize, u8) -> ControlFlow<B>,
    ) -> ControlFlow<B>;
}

pub(super) trait Probe {
    const EXTRA: usize;
    fn candidates<V: Block>(&self, bytes: &[u8]) -> V;
}

impl Probe for Nibbles {
    const EXTRA: usize = 2;
    #[inline(always)]
    fn candidates<V: Block>(&self, bytes: &[u8]) -> V {
        V::load(bytes)
            .nibbles(&self[0])
            .and(V::load(&bytes[1..]).nibbles(&self[1]))
            .and(V::load(&bytes[2..]).nibbles(&self[2]))
    }
}

impl Probe for Pairs {
    const EXTRA: usize = 3;
    #[inline(always)]
    fn candidates<V: Block>(&self, bytes: &[u8]) -> V {
        let [a, b, c, d] = std::array::from_fn(|i| V::load(&bytes[i..]));
        let left = a.pair(b, &self[0]).and(b.pair(c, &self[1]));
        let right = c.pair(a, &self[2]).and(c.pair(d, &self[3]));
        left.and(right).and(d.pair(b, &self[4]))
    }
}

impl Probe for Prefix {
    const EXTRA: usize = 5;
    #[inline(always)]
    fn candidates<V: Block>(&self, bytes: &[u8]) -> V {
        V::load(&bytes[1..])
            .member(V::load(&bytes[5..]), &self[0])
            .and(V::load(&bytes[2..]).member(V::load(&bytes[4..]), &self[1]))
    }
}

#[inline(always)]
fn scan<V: Block, P: Probe, B>(
    probe: &P,
    bytes: &[u8],
    mut visit: impl FnMut(usize, u8) -> ControlFlow<B>,
) -> ControlFlow<B, usize> {
    let size = V::LANES + P::EXTRA;
    let mut pos = 0;
    while pos + size <= bytes.len() {
        probe
            .candidates::<V>(&bytes[pos..pos + size])
            .visit(pos, &mut visit)?;
        pos += V::LANES;
    }
    // Cover a partial final block from the right. Replayed starts have
    // already reached the visitor and must not contribute a second time.
    if pos != 0 && pos + P::EXTRA < bytes.len() {
        let base = bytes.len() - size;
        probe
            .candidates::<V>(&bytes[base..])
            .visit(base, &mut |i, flags| {
                if i >= pos {
                    visit(i, flags)
                } else {
                    ControlFlow::Continue(())
                }
            })?;
        pos = bytes.len() - P::EXTRA;
    }
    ControlFlow::Continue(pos)
}

#[cfg(any(
    test,
    not(any(
        all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        ),
        all(target_arch = "wasm32", target_feature = "simd128"),
        target_arch = "x86",
        target_arch = "x86_64"
    ))
))]
mod scalar;
#[cfg(test)]
#[path = "../../../tests/unit/search/simd.rs"]
mod tests;
