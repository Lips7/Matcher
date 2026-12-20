#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod x86;

/// Returns None for non-ASCII input and otherwise whether it contains A..=Z.
#[inline]
pub(crate) fn ascii_uppercase(text: &str) -> Option<bool> {
    text.is_ascii().then(|| ascii_has_uppercase(text))
}

/// Check for uppercase in a string already validated as ASCII.
#[inline]
fn ascii_has_uppercase(text: &str) -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if text.len() >= 64 {
        return x86::has_uppercase(text.as_bytes());
    }
    #[cfg(all(target_arch = "aarch64", not(target_vendor = "apple")))]
    if text.len() >= 256 && std::arch::is_aarch64_feature_detected!("sve") {
        // SAFETY: SVE is available on this CPU.
        return unsafe { ascii_has_uppercase_sve(text.as_bytes()) };
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    if text.len() >= 64 {
        // SAFETY: this code is compiled only when the target enables NEON.
        return unsafe { ascii_has_uppercase_neon(text.as_bytes()) };
    }
    ascii_has_uppercase_swar(text)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
fn ascii_has_uppercase_neon(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;

    let a = vdupq_n_u8(b'A');
    let z = vdupq_n_u8(b'Z' - b'A');
    let upper = |block| vcleq_u8(vsubq_u8(block, a), z);
    let (blocks, tail) = bytes.as_chunks::<16>();
    let Some((first, blocks)) = blocks.split_first() else {
        return bytes.iter().any(u8::is_ascii_uppercase);
    };
    if vmaxvq_u8(upper(load(first))) != 0 {
        return true;
    }
    let (groups, blocks) = blocks.as_chunks::<4>();
    for group in groups {
        let x = upper(load(&group[0]));
        let y = upper(load(&group[1]));
        let z = upper(load(&group[2]));
        let w = upper(load(&group[3]));
        if vmaxvq_u8(vorrq_u8(vorrq_u8(x, y), vorrq_u8(z, w))) != 0 {
            return true;
        }
    }
    for block in blocks {
        if vmaxvq_u8(upper(load(block))) != 0 {
            return true;
        }
    }
    tail.iter().any(u8::is_ascii_uppercase)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[inline]
fn load(block: &[u8; 16]) -> std::arch::aarch64::uint8x16_t {
    // SAFETY: the reference points to 16 initialized bytes. NEON loads allow
    // unaligned addresses, and this target enables NEON.
    unsafe { std::arch::aarch64::vld1q_u8(block.as_ptr()) }
}

#[cfg(all(target_arch = "aarch64", not(target_vendor = "apple")))]
#[target_feature(enable = "sve")]
unsafe fn ascii_has_uppercase_sve(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;

    let lanes = svcntb() as usize;
    let mut offset = 0;
    while offset < bytes.len() {
        let active = svwhilelt_b8_u64(offset as u64, bytes.len() as u64);
        // SAFETY: active lanes are within the remaining initialized bytes.
        let v = unsafe { svld1_u8(active, bytes.as_ptr().add(offset)) };
        let delta = svsub_n_u8_x(active, v, b'A');
        if svptest_any(active, svcmple_n_u8(active, delta, b'Z' - b'A')) {
            return true;
        }
        offset += lanes;
    }
    false
}

pub(super) fn ascii_has_uppercase_swar(text: &str) -> bool {
    debug_assert!(text.is_ascii());
    // Add 0x80 - 'A' and 0x80 - ('Z' + 1) in each byte. A high bit
    // appears only for A..=Z. ASCII bytes are at most 0x7f, so neither
    // addition carries into the next byte.
    const HIGH: u64 = 0x8080_8080_8080_8080;
    const LOWER: u64 = 0x3f3f_3f3f_3f3f_3f3f;
    const UPPER: u64 = 0x2525_2525_2525_2525;
    let (chunks, remainder) = text.as_bytes().as_chunks::<8>();
    for &chunk in chunks {
        let word = u64::from_ne_bytes(chunk);
        if ((word + LOWER) & !(word + UPPER) & HIGH) != 0 {
            return true;
        }
    }
    remainder.iter().any(u8::is_ascii_uppercase)
}
