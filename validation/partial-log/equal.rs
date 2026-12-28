
#[test]
fn all_active_lanes_stop_at_the_last_complete_start() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = Backend::detect().into_iter();
    for backend in backends {
        for len in 0..=133 {
            // All valid starts pass and synthetic zeros would also pass
            // the pair and nibble filters. Padding cannot reach the visitor.
            let bytes = vec![0x80; len].into_boxed_slice();
            compare(backend, &[[[255; 16]; 2]; 3], &bytes);
            compare(backend, &[[255; 64]; 5], &bytes);
            compare(backend, &[[255; 64]; 2], &bytes);
        }
    }
}
