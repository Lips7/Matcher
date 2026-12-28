use super::{Block, ControlFlow, Table};
use std::arch::wasm32::*;

pub(super) type Bytes = v128;

#[inline(always)]
fn lookup(table: &[u8], index: Bytes) -> Bytes {
    i8x16_swizzle(Bytes::load(table), v128_and(index, u8x16_splat(15)))
}

impl Block for Bytes {
    const LANES: usize = 16;

    #[inline(always)]
    fn band(self, low: u8, width: u8) -> u64 {
        let d = u8x16_sub(self, u8x16_splat(low));
        u64::from(u8x16_bitmask(u8x16_le(d, u8x16_splat(width))))
    }

    #[inline(always)]
    fn load(bytes: &[u8]) -> Self {
        // SAFETY: the checked slice holds a complete unaligned vector.
        unsafe { v128_load(bytes[..16].as_ptr().cast()) }
    }

    #[inline(always)]
    fn and(self, other: Self) -> Self {
        v128_and(self, other)
    }

    #[inline(always)]
    fn nibbles(self, [lo, hi]: &[[u8; 16]; 2]) -> Self {
        lookup(lo, self).and(lookup(hi, u8x16_shr(self, 4)))
    }

    #[inline(always)]
    fn pair(self, other: Self, table: &Table) -> Self {
        lookup(
            table,
            u8x16_sub(u8x16_sub(self, other), u8x16_add(other, other)),
        )
    }

    #[inline(always)]
    fn member(self, other: Self, table: &Table) -> Self {
        let bits = lookup(&super::BITS, other);
        let valid = u8x16_eq(u8x16_shr(self, 6), u8x16_splat(2));
        valid.and(u8x16_eq(lookup(table, self).and(bits), bits))
    }

    #[inline(always)]
    fn visit<B>(
        self,
        start: usize,
        visit: &mut impl FnMut(usize, u8) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut mask = !u8x16_bitmask(u8x16_eq(self, u8x16_splat(0)));
        // SAFETY: a v128 is exactly sixteen little-endian bytes.
        let flags = unsafe { std::mem::transmute::<Self, [u8; 16]>(self) };
        while mask != 0 {
            let i = mask.trailing_zeros() as usize;
            visit(start + i, flags[i])?;
            mask &= mask - 1;
        }
        ControlFlow::Continue(())
    }
}
