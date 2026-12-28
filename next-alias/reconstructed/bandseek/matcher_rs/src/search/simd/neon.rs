use super::{Block, ControlFlow, MULTIPLIER, Table};
use std::arch::aarch64::*;

pub(super) type Bytes = uint8x16_t;

#[inline(always)]
fn lookup(table: &Table, row: Bytes) -> Bytes {
    // SAFETY: the table contains four complete vectors.
    unsafe { vqtbl4q_u8(vld1q_u8_x4(table.as_ptr()), row) }
}

impl Block for Bytes {
    const LANES: usize = 16;
    const BITS_PER_BYTE: usize = 4;

    #[inline(always)]
    fn band(self, low: u8, width: u8) -> u64 {
        // SAFETY: this module requires little-endian NEON. Narrow each
        // adjacent pair of 00/ff bytes to its middle two nibbles.
        unsafe {
            let d = vsubq_u8(self, vdupq_n_u8(low));
            let valid = vcleq_u8(d, vdupq_n_u8(width));
            let bits = vshrn_n_u16::<4>(vreinterpretq_u16_u8(valid));
            vget_lane_u64::<0>(vreinterpret_u64_u8(bits))
        }
    }

    #[inline(always)]
    fn load(bytes: &[u8]) -> Self {
        // SAFETY: this module requires NEON and the slice holds a complete vector.
        unsafe { vld1q_u8(bytes[..16].as_ptr()) }
    }

    #[inline(always)]
    fn and(self, other: Self) -> Self {
        // SAFETY: this module requires NEON.
        unsafe { vandq_u8(self, other) }
    }

    #[inline(always)]
    fn nibbles(self, [lo, hi]: &[[u8; 16]; 2]) -> Self {
        // SAFETY: this module requires NEON.
        unsafe {
            vqtbl1q_u8(Self::load(lo), vandq_u8(self, vdupq_n_u8(15)))
                .and(vqtbl1q_u8(Self::load(hi), vshrq_n_u8::<4>(self)))
        }
    }

    #[inline(always)]
    fn pair(self, other: Self, table: &Table) -> Self {
        // SAFETY: this module requires NEON.
        unsafe {
            let row = vmlaq_u8(self, other, vdupq_n_u8(MULTIPLIER));
            lookup(table, vandq_u8(row, vdupq_n_u8(63)))
        }
    }

    #[inline(always)]
    fn member(self, other: Self, table: &Table) -> Self {
        // SAFETY: this module requires NEON.
        unsafe {
            // Indices outside the UTF-8 continuation range return zero.
            let row = vsubq_u8(self, vdupq_n_u8(128));
            let bit = vshlq_u8(
                vdupq_n_u8(1),
                vreinterpretq_s8_u8(vandq_u8(other, vdupq_n_u8(7))),
            );
            vtstq_u8(lookup(table, row), bit)
        }
    }

    #[inline(always)]
    fn visit<B>(
        self,
        start: usize,
        visit: &mut impl FnMut(usize, u8) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        // SAFETY: this module requires NEON.
        if unsafe { vmaxvq_u8(self) } != 0 {
            // SAFETY: the little-endian vector has the same layout as 16 bytes.
            let mut bits = unsafe { std::mem::transmute::<Self, u128>(self) };
            while bits != 0 {
                let lane = bits.trailing_zeros() as usize / 8;
                visit(start + lane, (bits >> (8 * lane)) as u8)?;
                bits &= !(255u128 << (8 * lane));
            }
        }
        ControlFlow::Continue(())
    }
}
