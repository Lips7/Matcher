use super::*;

#[test]
fn supported_probes_preserve_every_relevant_key_and_tail() {
    let alphabet = "株式会社丽十カタカナ";
    let Some(impact) = Impact::build(alphabet) else {
        assert!(simd::Backend::detect().is_none_or(|b| b.rows() < 32));
        return;
    };
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = simd::Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = std::iter::once(impact.backend);
    let keys: Vec<_> = (0..=0x10ffff)
        .filter_map(char::from_u32)
        .filter(|&c| {
            crate::views::normalized_scalar(c)
                .is_some_and(|v| v.chars().any(|x| alphabet.contains(x)))
        })
        .collect();
    assert!(keys.contains(&'㍿') && keys.contains(&'丽'));
    for backend in backends {
        let probe = Impact { backend, ..*impact };
        assert!(!probe.clear(&" ".repeat(127)));
        for n in 128..260 {
            let clear = " ".repeat(n);
            assert!(probe.clear(&clear));
            let mut visits = Vec::new();
            let full = [[[u8::MAX; 16]; 2]; 3];
            let result = backend.scan(&full, clear.as_bytes(), |i, _| {
                visits.push(i);
                ControlFlow::Continue(())
            });
            assert_eq!(result, ControlFlow::<(), _>::Continue(n - 2));
            assert!(visits.into_iter().eq(0..n - 2));
            assert_eq!(
                backend.scan(&full, clear.as_bytes(), |i, _| ControlFlow::Break(i)),
                ControlFlow::Break(0)
            );
        }
        for &key in &keys {
            for i in 0..132 {
                let text = format!("{}{key}{}", " ".repeat(i), " ".repeat(132 - i));
                assert!(!probe.clear(&text), "{key} at {i}");
                let tail = format!("{}{key}", " ".repeat(128 + i));
                assert!(!probe.clear(&tail), "tail {key} at {i}");
            }
        }
    }
}

#[test]
fn empty_preimage_and_unsupported_keys() {
    assert!(Impact::build("α").is_none());
    assert!(Impact::build("a").is_none());
    assert!(Impact::build("🐱").is_none());
    if let Some(probe) = Impact::build("東京") {
        assert!(probe.empty);
        assert!(probe.clear("丽㍿Ａα"));
    }
}
