// Callers validate ASCII before dispatch.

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
#[path = "../../../tests/unit/views/ascii/x86.rs"]
mod tests;
