use super::*;

#[target_feature(enable = "avx2")]
pub(super) unsafe fn has_uppercase(bytes: &[u8]) -> bool {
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
