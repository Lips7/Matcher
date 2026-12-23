use super::*;

// Signed byte comparisons are valid for the ASCII input checked by the caller.
#[target_feature(enable = "sse2")]
pub(super) unsafe fn has_uppercase(bytes: &[u8]) -> bool {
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
