use super::*;

#[test]
fn expression_starts_verify_exact_bytes_and_preserve_overlap() {
    let mut words = [
        "aaaa",
        "aaaaa",
        "aaaab",
        "abcd",
        "abcdtail",
        "abcdxwxyz",
        "abcdywxyz",
        "abc猫犬xyz",
        "abc狗犬xyz",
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
            // The edges match but the middle may differ. Both cuts in
            // abc猫犬xyz split a UTF-8 scalar. Check before and after the
            // dense run that forces a return to the ordinary index.
            let edges = "abcdzwxyz abcdXwxyz abc猫犬xyz abc猫犯xyz abc狗犬XYZ";
            let text = format!(
                "{edges} aá {} BETA CAFÉ café aBCDtail FFI4 Ab{{d ab[D ab]d αBeTaCAT d猫 xyz {} {edges} {}",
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

#[test]
fn vector_candidates_match_all_twelve_directed_bucket_masks() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let backends = simd::Backend::supported();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let backends = simd::Backend::detect().into_iter();

    // Mix real prefixes, collisions, reversed bytes and partial vectors.
    let bytes: Vec<_> = (0..=255u8)
        .flat_map(|x| [x, x ^ 17, x.rotate_left(3), x.reverse_bits()])
        .collect();
    for backend in backends {
        let symbols = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .step_by(3)
            .map(|w| w.map(|x| x & !32));
        let tables = PairTables::build(backend, symbols);
        if backend.multiplier() == 1 {
            assert_eq!(tables.0[..6], tables.0[6..]);
        }
        let probe = FoldedPairs(tables);
        for len in [4, 19, 34, 67, 103, bytes.len()] {
            let input = &bytes[..len];
            let mut hits = Vec::new();
            let tail = backend
                .scan(&probe, input, |at, mask| {
                    hits.push((at, mask));
                    ControlFlow::<()>::Continue(())
                })
                .continue_value()
                .unwrap();
            let expected = input
                .windows(4)
                .take(tail)
                .enumerate()
                .filter_map(|(at, word)| {
                    let [a, b, c, d] = [word[0], word[1], word[2], word[3]].map(|x| x & !32);
                    let pairs = [
                        (a, b),
                        (b, c),
                        (c, a),
                        (c, d),
                        (d, b),
                        (d, a),
                        (b, a),
                        (c, b),
                        (a, c),
                        (d, c),
                        (b, d),
                        (a, d),
                    ];
                    let mask =
                        pairs
                            .into_iter()
                            .zip(&probe.0.0)
                            .fold(u8::MAX, |mask, ((x, y), table)| {
                                let index = x.wrapping_add(y.wrapping_mul(backend.multiplier()));
                                mask & table[usize::from(index) & (backend.rows() - 1)]
                            });
                    (mask != 0).then_some((at, mask))
                });
            assert!(hits.into_iter().eq(expected));
        }
    }
}

#[test]
fn packed_ends_cover_short_words_and_middle_bytes() {
    let alphabet = "aB[{9猫Z@".as_bytes();
    for folded in [false, true] {
        let mut storage = Vec::new();
        let mut cases = Vec::new();
        for n in 4..=64 {
            let word = alphabet.iter().copied().cycle().take(n).collect::<Vec<_>>();
            let entry = Entry::new(&word, folded, 0, &mut storage).unwrap();
            cases.push((word, entry));
        }
        for (word, entry) in cases {
            let check = |input: &[u8]| {
                let head = u32::from_le_bytes(*input.first_chunk().unwrap());
                let expected = input.get(..word.len()).is_some_and(|s| {
                    if folded {
                        s.eq_ignore_ascii_case(&word)
                    } else {
                        s == word
                    }
                });
                assert_eq!(entry.matches(head, input, &storage, folded), expected);
            };
            check(&word);
            check(&word.to_ascii_uppercase());
            check(&word.to_ascii_lowercase());
            if word.len() > 4 {
                check(&word[..word.len() - 1]);
            }
            let mut input = word.clone();
            input.push(0);
            check(&input);
            for i in 0..word.len() {
                for flip in [1, 0x20, 0x80] {
                    input[i] = word[i] ^ flip;
                    check(&input);
                }
                input[i] = word[i];
            }
        }
    }
}
