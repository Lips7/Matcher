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

#[cfg(test)]
#[path = "../../../../tests/unit/views/ascii/x86.rs"]
mod tests;
