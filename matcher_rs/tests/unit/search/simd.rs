use super::{Backend, Nibbles, Pairs, Prefix, Probe, scalar::Scalar, scan};
use std::ops::ControlFlow;

fn compare<P: Probe>(backend: Backend, probe: &P, bytes: &[u8]) {
    let mut got = Vec::new();
    let tail = backend
        .scan(probe, bytes, |i, flags| {
            got.push((i, flags));
            ControlFlow::<()>::Continue(())
        })
        .continue_value()
        .unwrap();
    assert!(tail <= bytes.len() && bytes.len() - tail < 64 + P::EXTRA);
    if backend.masked_loads() {
        assert_eq!(tail, bytes.len().saturating_sub(P::EXTRA));
    }
    if tail != 0 {
        assert_eq!(tail + P::EXTRA, bytes.len());
    }
    let mut expected = Vec::new();
    let collect = |i, flags| {
        expected.push((i, flags));
        ControlFlow::<()>::Continue(())
    };
    let covered = &bytes[..bytes.len().min(tail + P::EXTRA)];
    let end = match (backend.rows(), backend.multiplier()) {
        (16, 1) => scan::<Scalar<16, 1>, _, _>(probe, covered, collect),
        (16, _) => scan::<Scalar<16>, _, _>(probe, covered, collect),
        (32, 1) => scan::<Scalar<32, 1>, _, _>(probe, covered, collect),
        (64, super::VBMI_MULTIPLIER) => {
            scan::<Scalar<64, { super::VBMI_MULTIPLIER }>, _, _>(probe, covered, collect)
        }
        (64, _) => scan::<Scalar<64>, _, _>(probe, covered, collect),
        _ => unreachable!(),
    };
    assert_eq!(end, ControlFlow::Continue(tail));
    assert_eq!(
        got,
        expected,
        "width={}, len={}",
        backend.rows(),
        bytes.len()
    );
    let first = backend.scan(probe, bytes, |i, flags| ControlFlow::Break((i, flags)));
    assert_eq!(first.break_value(), expected.first().copied());
}

#[test]
fn available_scanners_preserve_bucket_bits_order_and_tails() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = Backend::detect().into_iter();
    let mut seed = 137u32;
    let mut byte = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    for backend in backends {
        for _ in 0..8 {
            let data: [u8; 320] = std::array::from_fn(|_| byte());
            let nibbles: Nibbles =
                std::array::from_fn(|_| std::array::from_fn(|_| std::array::from_fn(|_| byte())));
            let triples: super::Triples = std::array::from_fn(|_| std::array::from_fn(|_| byte()));
            let pairs: Pairs = std::array::from_fn(|_| std::array::from_fn(|_| byte()));
            let prefix: Prefix = std::array::from_fn(|_| std::array::from_fn(|_| byte()));
            for len in (0..=75).chain(125..=195) {
                let start = len % 64;
                let bytes = &data[start..start + len];
                compare(backend, &nibbles, bytes);
                compare(backend, &triples, bytes);
                compare(backend, &pairs, bytes);
                compare(backend, &prefix, bytes);
            }
        }
    }
}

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
            compare(backend, &[[255; 64]; 3], &bytes);
            compare(backend, &[[255; 64]; 6], &bytes);
            compare(backend, &[[255; 64]; 2], &bytes);
        }
    }
}
