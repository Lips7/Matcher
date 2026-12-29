type State = u32;
fn accepting_mask(states: &[State], first: State) -> u16 {
    debug_assert!(states.len() <= 16);
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    if let Some(chunk) = states.first_chunk::<16>() {
        use std::arch::x86_64::*;
        // SAFETY: SSE2 is enabled. The four unaligned reads cover exactly
        // the 16 initialized u32 states in this chunk.
        unsafe {
            let ptr = chunk.as_ptr();
            let sign = _mm_set1_epi32(i32::MIN);
            let limit = _mm_xor_si128(_mm_set1_epi32(first as i32), sign);
            let reject = |i| {
                let v = _mm_loadu_si128(ptr.add(i).cast());
                _mm_cmpgt_epi32(limit, _mm_xor_si128(v, sign))
            };
            let lo = _mm_packs_epi32(reject(0), reject(4));
            let hi = _mm_packs_epi32(reject(8), reject(12));
            return !(_mm_movemask_epi8(_mm_packs_epi16(lo, hi)) as u16);
        }
    }
    #[cfg(all(
        target_arch = "aarch64",
        target_feature = "neon",
        target_endian = "little"
    ))]
    if let Some(chunk) = states.first_chunk::<16>() {
        use std::arch::aarch64::*;
        // SAFETY: NEON is enabled. Each unaligned load reads four complete
        // states from this chunk, and the weights contain eight u16 lanes.
        unsafe {
            let ptr = chunk.as_ptr();
            let limit = vdupq_n_u32(first);
            let flags = |i| vreinterpretq_u16_u32(vcgeq_u32(vld1q_u32(ptr.add(i)), limit));
            let weights = vld1q_u16([1, 2, 4, 8, 16, 32, 64, 128].as_ptr());
            // Each comparison duplicates its truth value in both halfwords.
            // Keep the even halfwords, then sum disjoint powers of two.
            let half = |i| vandq_u16(vuzp1q_u16(flags(i), flags(i + 4)), weights);
            return vaddvq_u16(vorrq_u16(half(0), vshlq_n_u16::<8>(half(8))));
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    if let Some(chunk) = states.first_chunk::<16>() {
        use std::arch::wasm32::*;
        // SAFETY: simd128 is enabled. The four unaligned loads are wholly
        // inside this initialized chunk of sixteen u32 states.
        unsafe {
            let ptr = chunk.as_ptr();
            let limit = u32x4_splat(first);
            let flags = |i| u32x4_ge(v128_load(ptr.add(i).cast()), limit);
            // The comparison is unsigned. Signed narrowing preserves
            // each all-ones result as -1 through both packing steps.
            let lo = i16x8_narrow_i32x4(flags(0), flags(4));
            let hi = i16x8_narrow_i32x4(flags(8), flags(12));
            return u8x16_bitmask(i8x16_narrow_i16x8(lo, hi));
        }
    }
    let mut mask = 0;
    for (i, &state) in states.iter().enumerate() {
        mask |= u16::from(state >= first) << i;
    }
    mask
}
mod tests {
#[test]
fn state_masks_preserve_every_lane_combination_across_the_sign_bit() {
    let mut storage = [0u32; 19];
    for expected in 0..=u16::MAX {
        // Vary the start modulo a vector and clip across all tail lengths.
        let start = usize::from(expected & 3);
        let chunk = &mut storage[start..start + 16];
        for (i, state) in chunk.iter_mut().enumerate() {
            *state = if expected & (1 << i) == 0 {
                0x7fff_ffff
            } else {
                0x8000_0000
            };
        }
        assert_eq!(super::accepting_mask(chunk, 1 << 31), expected);
        let len = usize::from(expected % 17);
        let clipped = expected & ((1u32 << len) - 1) as u16;
        assert_eq!(super::accepting_mask(&chunk[..len], 1 << 31), clipped);
    }
}
}
