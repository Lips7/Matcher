use super::*;

#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn has_uppercase(bytes: &[u8]) -> bool {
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
