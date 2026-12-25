mod avx2;
mod avx512;
mod sse2;

// Callers validate ASCII before dispatch.

#[inline]
pub(super) fn has_uppercase(bytes: &[u8]) -> bool {
    // SAFETY: each function is called only after detecting its ISA.
    unsafe {
        if bytes.len() >= 256
            && std::is_x86_feature_detected!("avx512bw")
            && std::is_x86_feature_detected!("avx512f")
        {
            return avx512::has_uppercase(bytes);
        }
        if std::is_x86_feature_detected!("avx2") {
            return avx2::has_uppercase(bytes);
        }
        if std::is_x86_feature_detected!("sse2") {
            return sse2::has_uppercase(bytes);
        }
    }
    bytes.iter().any(u8::is_ascii_uppercase)
}

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

pub(super) fn can_compact() -> bool {
    std::is_x86_feature_detected!("ssse3")
}

#[target_feature(enable = "ssse3")]
pub(super) unsafe fn compact_alnum<const RUNS: bool>(
    blocks: &[[u8; 8]],
    output: *mut u8,
    mut keep_run: impl FnMut(usize, usize),
) -> usize {
    let mut written = 0;
    for (index, block) in blocks.iter().enumerate() {
        // SAFETY: both loads are exactly eight bytes, and each store is
        // within the caller's allocation of at least eight bytes per block.
        unsafe {
            let bytes = _mm_loadl_epi64(block.as_ptr().cast());
            let between = |x, lo, hi| {
                _mm_and_si128(
                    _mm_cmpgt_epi8(x, _mm_set1_epi8(lo)),
                    _mm_cmpgt_epi8(_mm_set1_epi8(hi), x),
                )
            };
            let digits = between(bytes, b'/' as i8, b':' as i8);
            let letters = between(
                _mm_or_si128(bytes, _mm_set1_epi8(32)),
                b'`' as i8,
                b'{' as i8,
            );
            let mask = _mm_movemask_epi8(_mm_or_si128(digits, letters)) as u8;
            let indices = _mm_loadl_epi64(super::DELETE_SHUFFLES[mask as usize].as_ptr().cast());
            _mm_storel_epi64(output.add(written).cast(), _mm_shuffle_epi8(bytes, indices));
            if RUNS {
                super::report_runs(index * 8, mask, &mut keep_run);
            }
            written += mask.count_ones() as usize;
        }
    }
    written
}

#[cfg(test)]
#[path = "../../../../tests/unit/views/ascii/x86.rs"]
mod tests;
