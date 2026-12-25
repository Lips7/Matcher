use std::arch::wasm32::*;

pub(super) fn can_compact() -> bool {
    true
}

pub(super) fn has_uppercase(bytes: &[u8]) -> bool {
    let (blocks, tail) = bytes.as_chunks::<16>();
    blocks.iter().any(|block| {
        // SAFETY: each input block holds a complete unaligned vector.
        let v = unsafe { v128_load(block.as_ptr().cast()) };
        v128_any_true(u8x16_le(u8x16_sub(v, u8x16_splat(b'A')), u8x16_splat(25)))
    }) || tail.iter().any(u8::is_ascii_uppercase)
}

pub(super) unsafe fn compact_alnum<const RUNS: bool>(
    blocks: &[[u8; 8]],
    output: *mut u8,
    mut keep_run: impl FnMut(usize, usize),
) -> usize {
    let mut written = 0;
    for (index, block) in blocks.iter().enumerate() {
        // SAFETY: both loads are exactly eight bytes. The caller reserves
        // at least eight bytes per input block for unaligned stores.
        unsafe {
            let bytes = v128_load64_zero(block.as_ptr().cast());
            let digit = u8x16_le(u8x16_sub(bytes, u8x16_splat(b'0')), u8x16_splat(9));
            let lower = v128_or(bytes, u8x16_splat(32));
            let letter = u8x16_le(u8x16_sub(lower, u8x16_splat(b'a')), u8x16_splat(25));
            let mask = u8x16_bitmask(v128_or(digit, letter)) as u8;
            let indices = v128_load64_zero(super::DELETE_SHUFFLES[mask as usize].as_ptr().cast());
            v128_store64_lane::<0>(i8x16_swizzle(bytes, indices), output.add(written).cast());
            if RUNS {
                super::report_runs(index * 8, mask, &mut keep_run);
            }
            written += mask.count_ones() as usize;
        }
    }
    written
}
