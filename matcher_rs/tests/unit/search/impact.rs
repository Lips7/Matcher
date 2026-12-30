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

#[test]
fn normalized_starts_cover_expansions_aliases_and_the_last_scalar() {
    let words = ["会社", "見学", "丽", "猫"];
    let Some(probe) = Impact::starts(&words) else {
        assert!(simd::Backend::detect().is_none_or(|b| b.rows() < 32));
        return;
    };
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = simd::Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = std::iter::once(probe.backend);
    for backend in backends {
        let scan = Impact { backend, ..*probe };
        for n in 0..128 {
            let text = format!("{}猫", " ".repeat(n));
            assert!(scan.skip(&text, |_| true) <= n);
        }
        for n in 128..260 {
            let pad = " ".repeat(n);
            for key in ["猫", "㍿", "会", "見", "⾒", "丽"] {
                let text = format!("{pad}{key}");
                assert_eq!(scan.skip(&text, |_| true), n, "{key} at {n}");
            }
            assert_eq!(scan.skip(&pad, |_| true), n);
        }
    }
    assert!(Impact::starts(&["one", "two"]).is_none());
    assert!(Impact::starts(&["α", "猫"]).is_none());
}

#[test]
fn clustered_starts_cover_leads_and_normalization_preimages() {
    let words = [
        "က", "ℂ", "会社", "丽", "猫", "倉", "愛", "英", "見", "ꀀ", "가", "저", "힣", "Ａ",
    ];
    let Some(probe) = Impact::starts(&words) else {
        assert!(simd::Backend::detect().is_none());
        return;
    };
    assert!(probe.clustered);
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = simd::Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = std::iter::once(probe.backend);
    for backend in backends {
        let scan = Impact { backend, ..*probe };
        for key in words.into_iter().chain(["㍿", "丽", "⾒"]) {
            for n in 128..260 {
                let text = format!("{}{key}", ".".repeat(n));
                assert_eq!(scan.skip(&text, |_| true), n, "{key} at {n}");
            }
        }
        let text = words.concat().repeat(64);
        let end = scan.skip(&text, |_| false);
        assert!(text.is_char_boundary(end));
        assert!(end < text.len());
    }
}

#[test]
fn clustered_starts_reject_saturated_tables() {
    let Some(backend) = simd::Backend::detect() else {
        return;
    };
    // Nine different leads force sharing. Equal continuation bytes
    // cover only 64 scalars per lead, but their nibble products admit
    // all 4096 combinations per lead.
    let symbols = (1..=9).flat_map(|lead| {
        (0..64).map(move |i| char::from_u32((lead << 12) | (i << 6) | i).unwrap())
    });
    assert!(Impact::compile(backend, symbols, true).is_none());
}
