use super::{BITS, Block, ControlFlow, Probe, Table};
#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[derive(Clone, Copy)]
pub(in crate::search) struct Backend(Width);

#[derive(Clone, Copy)]
enum Width {
    Ssse3,
    Avx2,
    Avx2Slim,
    Vbmi,
}

impl Backend {
    pub(in crate::search) fn detect() -> Option<Self> {
        Self::supported().next()
    }

    #[inline]
    pub(in crate::search) fn supported() -> impl Iterator<Item = Self> {
        [Width::Vbmi, Width::Avx2, Width::Avx2Slim, Width::Ssse3]
            .into_iter()
            .filter(|width| match width {
                Width::Vbmi => {
                    is_x86_feature_detected!("avx512vbmi")
                        && is_x86_feature_detected!("avx512bw")
                        && is_x86_feature_detected!("avx512f")
                }
                Width::Avx2 | Width::Avx2Slim => is_x86_feature_detected!("avx2"),
                Width::Ssse3 => is_x86_feature_detected!("ssse3"),
            })
            .map(Self)
    }

    // Both AVX2 layouts scan 32 starts. A 16-row table needs only
    // one shuffle when the same table is broadcast into both halves.
    pub(in crate::search) fn slim(self) -> Option<Self> {
        matches!(self.0, Width::Avx2).then_some(Self(Width::Avx2Slim))
    }

    #[inline]
    pub(in crate::search) fn masked_loads(self) -> bool {
        matches!(self.0, Width::Vbmi)
    }

    pub(in crate::search) const fn multiplier(self) -> u8 {
        match self.0 {
            Width::Avx2 | Width::Avx2Slim => 1,
            Width::Vbmi => super::VBMI_MULTIPLIER,
            _ => super::MULTIPLIER,
        }
    }

    pub(in crate::search) const fn rows(self) -> usize {
        match self.0 {
            Width::Ssse3 | Width::Avx2Slim => 16,
            Width::Avx2 => 32,
            Width::Vbmi => 64,
        }
    }

    pub(in crate::search) fn scan<B>(
        self,
        probe: &impl Probe,
        bytes: &[u8],
        visit: impl FnMut(usize, u8) -> ControlFlow<B>,
    ) -> ControlFlow<B, usize> {
        // SAFETY: supported checked the ISA before constructing this token.
        unsafe {
            match self.0 {
                Width::Ssse3 => ssse3::<false, _>(probe, bytes, visit),
                Width::Avx2 => avx2::<false, _>(probe, bytes, visit),
                Width::Avx2Slim => avx2::<true, _>(probe, bytes, visit),
                Width::Vbmi => vbmi::<false, _>(probe, bytes, visit),
            }
        }
    }
}

// Keep vector types private to the matching target_feature entry point.
// The broadcast shuffle always uses one 16-byte table per 128-bit lane.
macro_rules! kernel {
    ($name:ident, $feature:literal, $v:ty, $lanes:literal, $width:ident,
     $splat:ident, $hash:expr, $and:ident, $shr:ident,
     $shuffle:ident, $broadcast:expr, $lookup:expr, $eq:expr, $bits:expr
     $(, $masked_load:ident, $masked_move:ident)?) => {
        #[target_feature(enable = $feature)]
        unsafe fn $name<const SLIM: bool, B>(
            probe: &impl Probe,
            bytes: &[u8],
            visit: impl FnMut(usize, u8) -> ControlFlow<B>,
        ) -> ControlFlow<B, usize> {
            #[derive(Clone, Copy)]
            struct Bytes<const SLIM: bool>($v);
            impl<const SLIM: bool> Block for Bytes<SLIM> {
                const LANES: usize = $lanes;
                const ROWS: usize = if SLIM { 16 } else { Backend(Width::$width).rows() };
                const PAIR_MULTIPLIER: u8 = Backend(Width::$width).multiplier();
                #[inline(always)]
                fn load(bytes: &[u8]) -> Self {
                    // SAFETY: the checked slice holds the entire unaligned vector.
                    Self(unsafe { bytes[..$lanes].as_ptr().cast::<$v>().read_unaligned() })
                }
                $(
                #[inline(always)]
                fn partial<P: Probe>(probe: &P, bytes: &[u8]) -> Option<Self> {
                    let n = bytes.len().checked_sub(P::EXTRA)?;
                    if !(1..64).contains(&n) {
                        return None;
                    }
                    let active = (1u64 << n) - 1;
                    let result = probe.candidates(|i| {
                        let slice = &bytes[i..][..n];
                        // SAFETY: only the first n lanes are enabled and
                        // the checked slice contains exactly those bytes.
                        Self(unsafe { $masked_load(active, slice.as_ptr().cast()) })
                    });
                    // SAFETY: this block is local to the detected ISA.
                    // Padding cannot contribute candidates outside the slice.
                    Some(Self(unsafe { $masked_move(active, result.0) }))
                }
                )?
                #[inline(always)]
                fn and(self, other: Self) -> Self {
                    // SAFETY: this block is local to the detected ISA.
                    Self(unsafe { $and(self.0, other.0) })
                }
                #[inline(always)]
                fn nibbles(self, [lo, hi]: &[[u8; 16]; 2]) -> Self {
                    // SAFETY: this block is local to the detected ISA.
                    unsafe {
                        let shuffle = |table: &[u8; 16], x| {
                            $shuffle(($broadcast)(table), $and(x, $splat(15)))
                        };
                        Self($and(shuffle(lo, self.0), shuffle(hi, $shr::<4>(self.0))))
                    }
                }
                #[inline(always)]
                fn pair(self, other: Self, table: &Table) -> Self {
                    // SAFETY: this block is local to the detected ISA.
                    unsafe {
                        let hash = ($hash)(self.0, other.0);
                        Self(($lookup)(Self::load(table).0, hash, SLIM))
                    }
                }
                #[inline(always)]
                fn member(self, other: Self, table: &Table) -> Self {
                    // SAFETY: this block is local to the detected ISA.
                    unsafe {
                        let bit = $shuffle(($broadcast)(&BITS), $and(other.0, $splat(7)));
                        let row = ($lookup)(Self::load(table).0, self.0, SLIM);
                        let valid = ($eq)($and(self.0, $splat(-64)), $splat(-128));
                        Self($and(valid, ($eq)($and(row, bit), bit)))
                    }
                }
                #[inline(always)]
                fn visit<B>(
                    self,
                    start: usize,
                    visit: &mut impl FnMut(usize, u8) -> ControlFlow<B>,
                ) -> ControlFlow<B> {
                    // SAFETY: this block is local to the detected ISA. Each
                    // lane corresponds to one byte of the unaligned input.
                    let mut bits = unsafe { ($bits)(self.0) };
                    // SAFETY: vector and byte array have identical size and lane order.
                    let flags = unsafe { std::mem::transmute::<$v, [u8; $lanes]>(self.0) };
                    while bits != 0 {
                        let i = bits.trailing_zeros() as usize;
                        visit(start + i, flags[i])?;
                        bits &= bits - 1;
                    }
                    ControlFlow::Continue(())
                }
            }
            super::scan::<Bytes<SLIM>, _, _>(probe, bytes, visit)
        }
    };
}

kernel!(
    ssse3,
    "ssse3",
    __m128i,
    16,
    Ssse3,
    _mm_set1_epi8,
    |x, y| _mm_sub_epi8(_mm_sub_epi8(x, y), _mm_add_epi8(y, y)),
    _mm_and_si128,
    _mm_srli_epi16,
    _mm_shuffle_epi8,
    |t: &[u8; 16]| _mm_loadu_si128(t.as_ptr().cast()),
    |t, x, _| _mm_shuffle_epi8(t, _mm_and_si128(x, _mm_set1_epi8(15))),
    _mm_cmpeq_epi8,
    |v| !(_mm_movemask_epi8(_mm_cmpeq_epi8(v, _mm_setzero_si128())) as u16)
);

kernel!(
    avx2,
    "avx2",
    __m256i,
    32,
    Avx2,
    _mm256_set1_epi8,
    _mm256_add_epi8,
    _mm256_and_si256,
    _mm256_srli_epi16,
    _mm256_shuffle_epi8,
    |t: &[u8; 16]| _mm256_broadcastsi128_si256(_mm_loadu_si128(t.as_ptr().cast())),
    |t, x, slim| {
        // The low nibble selects one byte in each half. Bit four
        // selects the half, independently for each output byte.
        let lo = _mm256_permute2x128_si256::<0>(t, t);
        let index = _mm256_and_si256(x, _mm256_set1_epi8(15));
        let low = _mm256_shuffle_epi8(lo, index);
        if slim {
            return low;
        }
        let hi = _mm256_permute2x128_si256::<0x11>(t, t);
        _mm256_blendv_epi8(
            low,
            _mm256_shuffle_epi8(hi, index),
            _mm256_slli_epi16::<3>(x),
        )
    },
    _mm256_cmpeq_epi8,
    // Skip the byte comparison and movemask on empty blocks.
    |v| if _mm256_testz_si256(v, v) != 0 {
        0u32
    } else {
        !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(v, _mm256_setzero_si256())) as u32)
    }
);

kernel!(
    vbmi,
    "avx512vbmi,avx512bw",
    __m512i,
    64,
    Vbmi,
    _mm512_set1_epi8,
    |x, y| _mm512_sub_epi8(x, _mm512_add_epi8(y, y)),
    _mm512_and_si512,
    _mm512_srli_epi16,
    _mm512_shuffle_epi8,
    |t: &[u8; 16]| _mm512_broadcast_i32x4(_mm_loadu_si128(t.as_ptr().cast())),
    |t, x, _| _mm512_permutexvar_epi8(x, t),
    |x, y| _mm512_movm_epi8(_mm512_cmpeq_epi8_mask(x, y)),
    |v| _mm512_cmpneq_epi8_mask(v, _mm512_setzero_si512()),
    _mm512_maskz_loadu_epi8,
    _mm512_maskz_mov_epi8
);
