//! x86 byte scans. The caller validates ASCII before dispatch.

#[inline]
pub(super) fn has_uppercase(bytes: &[u8]) -> bool {
    // SAFETY: each function is called only after detecting its ISA.
    unsafe {
        if bytes.len() >= 256
            && std::is_x86_feature_detected!("avx512bw")
            && std::is_x86_feature_detected!("avx512f")
        {
            return ascii_has_uppercase_avx512(bytes);
        }
        if std::is_x86_feature_detected!("avx2") {
            return ascii_has_uppercase_avx2(bytes);
        }
        if std::is_x86_feature_detected!("sse2") {
            return ascii_has_uppercase_sse2(bytes);
        }
    }
    bytes.iter().any(u8::is_ascii_uppercase)
}

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

// Signed byte comparisons are valid for the ASCII input checked by the caller.
#[target_feature(enable = "sse2")]
unsafe fn ascii_has_uppercase_sse2(bytes: &[u8]) -> bool {
    let (blocks, tail) = bytes.as_chunks::<16>();
    for block in blocks {
        // SAFETY: block contains 16 initialized bytes; the load allows
        // unaligned data.
        let v = unsafe { _mm_loadu_si128(block.as_ptr().cast()) };
        if _mm_movemask_epi8(_mm_and_si128(
            _mm_cmpgt_epi8(v, _mm_set1_epi8(b'@' as i8)),
            _mm_cmpgt_epi8(_mm_set1_epi8(b'[' as i8), v),
        )) != 0
        {
            return true;
        }
    }
    tail.iter().any(u8::is_ascii_uppercase)
}

#[target_feature(enable = "avx2")]
unsafe fn ascii_has_uppercase_avx2(bytes: &[u8]) -> bool {
    // AVX alone does not provide 256-bit integer byte comparisons.
    let (blocks, tail) = bytes.as_chunks::<32>();
    for block in blocks {
        // SAFETY: block contains 32 initialized bytes; the load allows
        // unaligned data.
        let v = unsafe { _mm256_loadu_si256(block.as_ptr().cast()) };
        if _mm256_movemask_epi8(_mm256_and_si256(
            _mm256_cmpgt_epi8(v, _mm256_set1_epi8(b'@' as i8)),
            _mm256_cmpgt_epi8(_mm256_set1_epi8(b'[' as i8), v),
        )) != 0
        {
            return true;
        }
    }
    tail.iter().any(u8::is_ascii_uppercase)
}

#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn ascii_has_uppercase_avx512(bytes: &[u8]) -> bool {
    let (blocks, tail) = bytes.as_chunks::<64>();
    for block in blocks {
        // SAFETY: block contains 64 initialized bytes; the load allows
        // unaligned data.
        let v = unsafe { _mm512_loadu_si512(block.as_ptr().cast()) };
        let upper = _mm512_cmp_epi8_mask::<_MM_CMPINT_LT>(_mm512_set1_epi8(b'@' as i8), v)
            & _mm512_cmp_epi8_mask::<_MM_CMPINT_LT>(v, _mm512_set1_epi8(b'[' as i8));
        if upper != 0 {
            return true;
        }
    }
    tail.iter().any(u8::is_ascii_uppercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_kernels_match_scalar() {
        for len in [
            0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257, 319, 320, 511,
        ] {
            for offset in 0..=16 {
                let mut storage = vec![b'a'; offset + len];
                let positions = [
                    0,
                    1,
                    7,
                    15,
                    16,
                    31,
                    32,
                    63,
                    64,
                    len / 2,
                    len.saturating_sub(1),
                ];
                for pos in positions {
                    if pos >= len {
                        continue;
                    }
                    for byte in [b'@', b'A', b'Z', b'[', 0, 127] {
                        storage[offset..].fill(b'a');
                        storage[offset + pos] = byte;
                        let bytes = &storage[offset..];
                        let expected = bytes.iter().any(u8::is_ascii_uppercase);
                        assert_eq!(has_uppercase(bytes), expected);
                        // SAFETY: each ISA is checked immediately before use.
                        unsafe {
                            if std::is_x86_feature_detected!("sse2") {
                                assert_eq!(ascii_has_uppercase_sse2(bytes), expected);
                            }
                            if std::is_x86_feature_detected!("avx2") {
                                assert_eq!(ascii_has_uppercase_avx2(bytes), expected);
                            }
                            if std::is_x86_feature_detected!("avx512bw")
                                && std::is_x86_feature_detected!("avx512f")
                            {
                                assert_eq!(ascii_has_uppercase_avx512(bytes), expected);
                            }
                        }
                    }
                }
            }
        }
    }
}
