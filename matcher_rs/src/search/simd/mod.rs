//! One scan per query, with CPU selection outside the block loop.
//! Each vector covers complete starts. Callers verify candidates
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
pub(super) type Triples = [Table; 3];
pub(super) type Pairs = [Table; 6];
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

        pub(in crate::search) fn masked_loads(self) -> bool {
            false
        }

        pub(in crate::search) fn multiplier(self) -> u8 {
            MULTIPLIER
        }

        pub(in crate::search) fn rows(self) -> usize {
            Bytes::ROWS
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

impl Backend {
    // Bound candidate verification on dense inputs. Err gives the first
    // unchecked start for the ordinary scanner. Continue gives the tail.
    #[inline]
    pub(super) fn scan_sparse<B>(
        self,
        probe: &impl Probe,
        bytes: &[u8],
        mut visit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<Result<B, usize>, usize> {
        let mut work = 0;
        self.scan(probe, bytes, |at, _| {
            if work > 6 + at / 12 {
                return ControlFlow::Break(Err(at));
            }
            work += 1;
            visit(at).map_break(Ok)
        })
    }
}

// VBMI uses x - 2*y. Doubling bytes directly avoids widening
// multiplication and leaves room for a sixth independent pair.
pub(super) const VBMI_MULTIPLIER: u8 = (-2i8) as u8;

// Default pair hash. NEON can multiply-add directly. SSSE3 and
// Wasm use x - 3*y. AVX2 selects x + y for both table sizes.
pub(super) const MULTIPLIER: u8 = if cfg!(target_arch = "aarch64") {
    13
} else {
    (-3i8) as u8
};

pub(super) trait Block: Copy {
    const LANES: usize;
    const ROWS: usize = 16;
    fn load(bytes: &[u8]) -> Self;
    // A backend with masked loads can probe a single short vector.
    fn partial<P: Probe>(_probe: &P, _bytes: &[u8]) -> Option<Self> {
        None
    }
    fn and(self, other: Self) -> Self;
    fn nibbles(self, tables: &[[u8; 16]; 2]) -> Self;
    fn pair(self, other: Self, table: &Table) -> Self;
    fn member(self, other: Self, table: &Table) -> Self;
    // Keep the probe shape in sync with the hash used to build its tables.
    const PAIR_MULTIPLIER: u8 = MULTIPLIER;
    fn visit<B>(
        self,
        start: usize,
        visit: &mut impl FnMut(usize, u8) -> ControlFlow<B>,
    ) -> ControlFlow<B>;
}

pub(super) trait Probe {
    const EXTRA: usize;
    // Every offset is at most EXTRA. The caller supplies the same
    // number of valid starts in each load, even in a partial block.
    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V;
}

impl Probe for Triples {
    const EXTRA: usize = 2;
    #[inline(always)]
    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V {
        // A 64-entry lookup replaces both nibble shuffles. On smaller
        // tables keep both nibbles to avoid excessive aliasing.
        // Keep all vector operations in the backend's target-feature scope.
        let [a, b, c] = [load(0), load(1), load(2)];
        if V::ROWS == 64 {
            // A zero second operand leaves the first index unchanged.
            let zero = V::load(&[0; 64]);
            a.pair(zero, &self[0])
                .and(b.pair(zero, &self[1]))
                .and(c.pair(zero, &self[2]))
        } else {
            let [x, y, z] = self;
            a.nibbles(x.as_chunks::<16>().0.first_chunk().unwrap())
                .and(b.nibbles(y.as_chunks::<16>().0.first_chunk().unwrap()))
                .and(c.nibbles(z.as_chunks::<16>().0.first_chunk().unwrap()))
        }
    }
}

impl Probe for Nibbles {
    const EXTRA: usize = 2;
    #[inline(always)]
    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V {
        load(0)
            .nibbles(&self[0])
            .and(load(1).nibbles(&self[1]))
            .and(load(2).nibbles(&self[2]))
    }
}

impl Probe for Pairs {
    const EXTRA: usize = 3;
    #[inline(always)]
    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V {
        // Keep all four loads in the backend's target-feature scope.
        let [a, b, c, d] = [load(0), load(1), load(2), load(3)];
        let left = a.pair(b, &self[0]).and(b.pair(c, &self[1]));
        let right = c.pair(a, &self[2]).and(c.pair(d, &self[3]));
        let candidates = left.and(right).and(d.pair(b, &self[4]));
        if V::PAIR_MULTIPLIER == VBMI_MULTIPLIER {
            candidates.and(d.pair(a, &self[5]))
        } else {
            candidates
        }
    }
}

impl Probe for Prefix {
    const EXTRA: usize = 5;
    #[inline(always)]
    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V {
        load(1)
            .member(load(5), &self[0])
            .and(load(2).member(load(4), &self[1]))
    }
}

#[inline(always)]
fn scan<V: Block, P: Probe, B>(
    probe: &P,
    bytes: &[u8],
    mut visit: impl FnMut(usize, u8) -> ControlFlow<B>,
) -> ControlFlow<B, usize> {
    let size = V::LANES + P::EXTRA;
    if bytes.len() < size {
        if let Some(v) = V::partial(probe, bytes) {
            v.visit(0, &mut visit)?;
            return ControlFlow::Continue(bytes.len() - P::EXTRA);
        }
        return ControlFlow::Continue(0);
    }
    let mut pos = 0;
    while pos + size <= bytes.len() {
        probe
            .candidates::<V>(|i| V::load(&bytes[pos + i..pos + size]))
            .visit(pos, &mut visit)?;
        pos += V::LANES;
    }
    // Cover a partial final block from the right. Replayed starts have
    // already reached the visitor and must not contribute a second time.
    if pos + P::EXTRA < bytes.len() {
        let base = bytes.len() - size;
        probe
            .candidates::<V>(|i| V::load(&bytes[base + i..]))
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
