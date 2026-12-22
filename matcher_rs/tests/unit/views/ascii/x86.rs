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
