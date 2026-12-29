use super::*;

#[test]
fn expression_starts_verify_exact_bytes_and_preserve_overlap() {
    let mut words = [
        "aaaa",
        "aaaaa",
        "aaaab",
        "abcd",
        "abcdtail",
        "ab{d",
        "ab[d",
        "beta",
        "café",
        "dcat",
        "d猫",
        "ffi4",
        "four",
        "jazz",
        "links",
        "news",
        "ocean",
        "quiet",
        "room",
        "seal",
        "tone",
        "words",
        "zinc",
        "αbeta",
        "αbetacat",
    ];
    words.sort_unstable();
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = simd::Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = simd::Backend::detect().into_iter();
    for backend in backends {
        for folded in [false, true] {
            let plan = Quads::with_backend(&words, folded, backend).unwrap();
            let index = if folded {
                Index::build_ascii_folded(&words).unwrap().unwrap()
            } else {
                Index::build(&words, false).unwrap()
            };
            let text = format!(
                "aá {} BETA CAFÉ café aBCDtail FFI4 Ab{{d ab[D ab]d αBeTaCAT d猫 xyz {} {}",
                words.join("/"),
                "a".repeat(500),
                words.join(" ")
            );
            for pad in 0..129 {
                let sample = format!("{}{}", "x".repeat(pad), text);
                for t in [
                    &sample[..pad],
                    &*sample,
                    &sample[..sample.floor_char_boundary(2 * pad + 1)],
                ] {
                    let mut actual = Vec::new();
                    let mut last = vec![None; words.len()];
                    let mut expected = Vec::new();
                    for (id, word) in words.iter().enumerate() {
                        let width = word.len();
                        for (start, bytes) in t.as_bytes().windows(width).enumerate() {
                            let same = if folded {
                                bytes.eq_ignore_ascii_case(word.as_bytes())
                            } else {
                                bytes == word.as_bytes()
                            };
                            if same {
                                expected.push((id, start, start + width));
                            }
                        }
                    }
                    let result = plan.visit::<()>(&index, t, false, &mut |id, span| {
                        assert!(last[id].is_none_or(|start| start < span.start));
                        last[id] = Some(span.start);
                        actual.push((id, span.start, span.end));
                        ControlFlow::Continue(())
                    });
                    assert!(result.is_continue());
                    actual.sort_unstable();
                    assert_eq!(
                        actual,
                        expected,
                        "folded={folded}, pad={pad}, bytes={}",
                        t.len()
                    );
                }
            }
        }
    }
}

#[test]
fn continuation_candidates_cover_every_backend_and_byte_alignment() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = simd::Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = simd::Backend::detect().into_iter();

    for backend in backends {
        // Also exercise the narrow ISA encodings independently of the
        // cost gate, which leaves narrow machines on prefix hashes.
        let word = "中文";
        let b = word.as_bytes();
        let filter = Continuations {
            backend,
            tables: PairTables::build(backend, std::iter::once([b[1], b[2], b[4], b[5]])),
        };
        for pad in 0..=130 {
            let text = format!("{}中文🙂中文", "x".repeat(pad));
            let mut starts = Vec::new();
            let boundary = filter
                .scan::<()>(text.as_bytes(), |i| {
                    assert!(i + 6 <= text.len());
                    starts.push(i);
                    ControlFlow::Continue(())
                })
                .continue_value()
                .unwrap();
            assert!(starts.windows(2).all(|s| s[0] < s[1]));
            for at in [pad, text.len() - word.len()] {
                assert!(at >= boundary || starts.contains(&at));
            }
        }
    }
}
