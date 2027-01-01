use matcher_rs::{Matcher, MatcherError, RuleError, Transform as T};

#[test]
fn late_conditional_first_keeps_left_context_and_vetoes() {
    let matcher = Matcher::builder()
        .add_expression(1, T::NONE, r"\brare&other~blocked")
        .add_literal(2, T::NONE, "direct")
        .add_literal(3, T::NONE, "another")
        .build()
        .unwrap();
    let prefix = "空".repeat(2048);
    for (tail, id) in [
        ("rare other direct", 2),
        ("🙂rare other direct", 1),
        ("🙂rare other direct blocked", 2),
        ("blocked rare other direct", 2),
    ] {
        let text = format!("{prefix}{tail}");
        let first = matcher.find(&text).unwrap();
        assert_eq!(first.id, id);
        assert_eq!(
            &text[first.range()],
            if id == 1 { "rare other" } else { "direct" }
        );
    }
}

#[test]
fn literal_metadata_round_trips_without_parsing_operators() {
    let terms = ["AT&T", "a|b", "~bad", r"\bcat\b", "|=escaped", "a\\b", "x"];
    let m = terms
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, s)| {
            b.add_literal(i as u32, T::NONE, *s)
        })
        .build()
        .unwrap();
    assert!(!m.is_match("T..AT cat bad"));
    assert_eq!(m.rule(0).unwrap().text, "AT&T");
    assert_eq!(m.rule(6).unwrap().text, "x");
    let copy = (0..terms.len() as u32)
        .map(|id| m.rule(id).unwrap())
        .fold(Matcher::builder(), |b, r| {
            b.add_literal(r.id, r.transform, r.text)
        })
        .build()
        .unwrap();
    for (i, word) in terms.iter().enumerate() {
        assert!(m.match_ids(word).contains(&(i as u32)));
        assert_eq!(copy.find(word), m.find(word));
    }
    #[cfg(feature = "serde")]
    {
        let restored: Matcher = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        for id in 0..terms.len() as u32 {
            assert_eq!(m.rule(id), restored.rule(id));
        }
        assert_eq!(m.batch_find(&terms), restored.batch_find(&terms));
    }
}

#[test]
fn literal_views_keep_offsets_and_validation() {
    let m = Matcher::builder()
        .add_literal(1, T::DELETE | T::NORMALIZE, "AT&T")
        .add_expression(2, T::NONE, "AT&T")
        .build()
        .unwrap();
    assert_eq!(m.match_ids("T..AT"), [2]);
    assert_eq!(m.find("猫ＡＴ&Ｔ").unwrap().range(), 3..13);
    assert!(!m.is_match("att"));
    for s in ["", "|="] {
        assert!(matches!(
            Matcher::builder().add_expression(1, T::NONE, s).build(),
            Err(MatcherError::InvalidRule {
                reason: RuleError::EmptyAlternative,
                ..
            })
        ));
    }
    assert!(
        Matcher::builder()
            .add_literal(1, T::NONE, "")
            .build()
            .is_err()
    );
    assert!(
        Matcher::builder()
            .add_literal(1, T::DIACRITIC, "\u{301}")
            .build()
            .is_err()
    );
}

#[test]
fn mixed_rules_match_independent_evaluators() {
    // The same spelling has multiple subscribers, including a lower-ID
    // conditional rule that can invalidate an otherwise plausible first hit.
    let rules = [
        (0, r"\bcat\b"),
        (1, "alpha~reject"),
        (2, "beta{2,}"),
        (3, "prefix&end"),
        (4, "cat"),
        (5, "alpha"),
        (6, "beta|other"),
        (7, "end"),
        (8, "fix"),
        (9, "hello"),
        (10, "abc"),
        (11, "ab"),
        (12, "spare"),
        (13, "AT&T"),
        (14, "aaa{2,}"),
        (15, r"\btest|test\b"),
        (16, "xword"),
        (17, "ffi"),
        (18, "longer"),
        (19, "needle"),
    ];
    for flags in [T::NONE, T::NORMALIZE] {
        let m = rules
            .iter()
            .fold(Matcher::builder(), |b, &(id, s)| {
                b.add_expression(id, flags, s)
            })
            .build()
            .unwrap();
        let singles = rules.map(|(id, s)| {
            Matcher::builder()
                .add_expression(id, flags, s)
                .build()
                .unwrap()
        });
        let docs = [
            "cat",
            "cats",
            "🔥cat",
            "xcat! test",
            "alpha",
            "alpha reject",
            "beta",
            "beta beta",
            "prefix end",
            "aaaa",
            "AT&T",
            "abc",
            "needle",
            "ﬃ",
            "HELLO CAT",
            "no match",
        ];
        for s in docs {
            for text in [
                s.to_owned(),
                format!("{} {s} {}", " ".repeat(8190), "hello ".repeat(900)),
                format!("needle {} {s} reject", " ".repeat(16384)),
            ] {
                let mut expected: Vec<_> =
                    singles.iter().filter_map(|one| one.find(&text)).collect();
                expected.sort_by_key(|h| h.id);
                let first = expected
                    .iter()
                    .min_by_key(|h| (h.start, h.end, h.id))
                    .copied();
                assert_eq!(m.find(&text), first, "{flags} {s}");
                assert_eq!(m.is_match(&text), first.is_some());
                assert_eq!(m.find_any(&text).is_some(), first.is_some());
                if let Some(id) = m.find_any(&text) {
                    assert!(expected.iter().any(|h| h.id == id));
                }
                let mut hits = m.find_all(&text);
                hits.sort_by_key(|h| h.id);
                assert_eq!(hits, expected);
                let mut ids = vec![u32::MAX];
                m.match_ids_into(&text, &mut ids);
                ids.sort_unstable();
                assert_eq!(ids, expected.iter().map(|h| h.id).collect::<Vec<_>>());
            }
        }
    }
}

#[test]
fn long_block_hits_and_late_conditions_preserve_all_batch_rows() {
    for flags in [T::NONE, T::NORMALIZE] {
        let base = || {
            (0..1024).fold(Matcher::builder(), |b, i| {
                b.add_literal(i, flags, format!("key{i:04}"))
            })
        };
        let m = base()
            .add_expression(1100, flags, r"\bguard\b")
            .add_expression(1101, flags, "start&end~veto")
            .add_expression(1102, flags, "key0001|alias")
            .add_expression(1103, flags, "twice{2,}")
            .build()
            .unwrap();
        let pure = base().build().unwrap();
        let prefix = format!("key0001 {}key0002", " ".repeat(8181));
        for (model, expected) in [(&pure, vec![1, 2]), (&m, vec![1, 2, 1102])] {
            assert_eq!(model.find(&prefix).unwrap().id, 1);
            let mut ids = model.match_ids(&prefix);
            ids.sort_unstable();
            assert_eq!(ids, expected);
        }
        let mixed = format!("start {prefix} guard twice twice end");
        let veto = format!("{mixed} veto");
        let rejected = format!("{prefix} xguard twice");
        let docs = [veto.as_str(), &mixed, &prefix, &rejected, ""];
        let mut ids = m.batch_match_ids(&docs);
        for (i, expected) in [
            vec![1, 2, 1100, 1102, 1103],
            vec![1, 2, 1100, 1101, 1102, 1103],
            vec![1, 2, 1102],
            vec![1, 2, 1102],
            vec![],
        ]
        .iter()
        .enumerate()
        {
            let row = &mut ids[i];
            row.sort_unstable();
            assert_eq!(row, expected);
        }
        assert_eq!(m.find(&mixed).unwrap().id, 1101);
        assert_eq!(m.find(&veto).unwrap().id, 1);
    }
}

#[test]
fn shared_literals_preserve_sparse_ids_and_byte_ranges() {
    let ids = [91, 37, 12, 5, 2, 1, 0, 400, 801, 1700];
    let m = ids
        .iter()
        .fold(Matcher::builder(), |b, &id| {
            b.add_literal(id, T::NONE, "猫")
        })
        .build()
        .unwrap();
    let docs = ["🙂猫猫", "猫", "none", "é猫", ""];
    for (mut row, text) in m.batch_match_ids(&docs).into_iter().zip(docs) {
        let mut expected_ids = if text.contains("猫") {
            ids.to_vec()
        } else {
            vec![]
        };
        expected_ids.sort_unstable();
        row.sort_unstable();
        assert_eq!(row, expected_ids);
        let mut hits = m.find_all(text);
        hits.sort_by_key(|h| h.id);
        assert_eq!(hits.iter().map(|h| h.id).collect::<Vec<_>>(), expected_ids);
        if let Some(start) = text.find("猫") {
            assert!(
                hits.iter()
                    .all(|h| h.range() == (start..start + "猫".len()))
            );
        }
        assert_eq!(m.find_any(text).is_some(), !expected_ids.is_empty());
        if let Some(id) = m.find_any(text) {
            assert!(expected_ids.contains(&id));
        }
    }
}

#[test]
fn shared_alternatives_preserve_earlier_winners() {
    let m = (0..12)
        .rev()
        .fold(Matcher::builder(), |b, id| {
            b.add_expression(id, T::NONE, format!("shared|alt{id:02}"))
        })
        .build()
        .unwrap();
    for text in [
        "猫 alt07 shared",
        "猫 alt07 shared shared shared",
        "🙂shared alt07",
        "alt03",
        "none",
    ] {
        let mut expected: Vec<_> = (0..12)
            .filter_map(|id| {
                let alt = format!("alt{id:02}");
                let (start, word) = ["shared", alt.as_str()]
                    .into_iter()
                    .filter_map(|word| text.find(word).map(|start| (start, word)))
                    .min_by_key(|(start, word)| (*start, word.len()))?;
                Some(matcher_rs::Match {
                    id,
                    start,
                    end: start + word.len(),
                })
            })
            .collect();
        expected.sort_by_key(|h| h.id);
        let mut hits = m.find_all(text);
        hits.sort_by_key(|h| h.id);
        assert_eq!(hits, expected);
        assert_eq!(
            m.find(text),
            expected
                .iter()
                .min_by_key(|h| (h.start, h.end, h.id))
                .copied()
        );
        assert_eq!(m.find_any(text).is_some(), !expected.is_empty());
        if let Some(id) = m.find_any(text) {
            assert!(expected.iter().any(|h| h.id == id));
        }
    }
}

#[test]
fn romanized_substrings_preserve_source_bytes_and_guards() {
    for (rule, text, hit) in [
        ("zhong", "🙂中", Some((4, "中"))),
        ("hon", "🙂中", Some((4, "中"))),
        ("hon", "ézhong", Some((3, "hon"))),
        ("zhong", "中 then zhong", Some((0, "中"))),
        ("zhong", "zhong then 中", Some((0, "zhong"))),
        ("zhong guo", "中国", Some((0, "中国"))),
        ("zhongguo", "中国", None),
        ("hongw", "中文", None),
        ("zhong  guo", "中国", None),
        ("zhong  guo", "中  国", Some((0, "中  国"))),
        ("中", "zhong!", Some((0, "zhong"))),
        ("中", "azhong", None),
        ("西", "xian", None),
    ] {
        let m = Matcher::builder()
            .add_literal(42, T::ROMANIZE, rule)
            .build()
            .unwrap();
        let expected = hit.map(|(start, word)| matcher_rs::Match {
            id: 42,
            start,
            end: start + word.len(),
        });
        assert_eq!(m.find_all(text), expected.as_slice(), "{rule} {text}");
        assert_eq!(m.find_any(text), expected.map(|h| h.id), "{rule} {text}");
        assert_eq!(m.match_ids(text), expected.map(|h| h.id).as_slice());
    }
}

#[test]
fn romanized_ascii_first_agrees_with_projected_rules() {
    for word in ["zhong", "hon", "guo", "wen"] {
        let literal = Matcher::builder()
            .add_literal(9, T::ROMANIZE, word)
            .build()
            .unwrap();
        // A veto forces the general projected path. It never occurs in these inputs.
        let projected = Matcher::builder()
            .add_expression(9, T::ROMANIZE, format!("{word}~never_veto"))
            .build()
            .unwrap();
        for text in [
            "中国",
            "中 国",
            "中  国",
            "中文",
            "zhong",
            "azhong",
            "zhong中",
            "中zhong",
            "🙂中国 zhong",
            "zhong guo",
            "中\t国",
            "无匹配",
        ] {
            for pad in [0, 63, 512] {
                let input = format!("{}{text}", ".".repeat(pad));
                assert_eq!(
                    literal.find(&input),
                    projected.find(&input),
                    "{word} {input:?}"
                );
                assert_eq!(
                    literal.find_all(&input),
                    projected.find_all(&input),
                    "{word} {input:?}"
                );
            }
        }
    }
}

#[test]
fn mixed_transform_views_match_independent_rules() {
    for rules in [
        vec![
            (90, T::VARIANT | T::ROMANIZE, "alpha&omega~veto"),
            (7, T::NORMALIZE | T::ROMANIZE, "alpha|omega"),
            (3, T::VARIANT, "alpha"),
            (1, T::NONE, "alpha"),
            (51, T::VARIANT, "omega"),
            (17, T::NONE, "omega~veto"),
        ],
        vec![
            (50, T::ROMANIZE, "zhong guo"),
            (8, T::ROMANIZE, "zhong"),
            (4, T::ROMANIZE, "hon"),
            (2, T::ROMANIZE, "国"),
            (71, T::ROMANIZE, "zhong  guo"),
            (9, T::ROMANIZE, "guo~veto"),
        ],
        vec![
            (40, T::ROMANIZE, "zh"),
            (1, T::ROMANIZE, "zhong"),
            (4, T::ROMANIZE, "hon"),
            (3, T::ROMANIZE, "guo"),
            (22, T::NORMALIZE, "alpha"),
            (18, T::NONE, "omega"),
        ],
    ] {
        let combined = rules
            .iter()
            .fold(Matcher::builder(), |b, &(id, flags, rule)| {
                b.add_expression(id, flags, rule)
            })
            .build()
            .unwrap();
        let singles: Vec<_> = rules
            .iter()
            .map(|&(id, flags, rule)| {
                Matcher::builder()
                    .add_expression(id, flags, rule)
                    .build()
                    .unwrap()
            })
            .collect();
        let late = format!("alpha omega {} veto", ".".repeat(8192));
        let crossing = format!("{}中国 zhong", ".".repeat(63));
        let docs = [
            "alpha omega",
            "alpha",
            "omega",
            "alpha omega veto",
            &late,
            &crossing,
            "中国",
            "中  国",
            "zhong guo",
            "🙂中国 zhong",
            "zhong中",
            "",
        ];
        for _ in 0..3 {
            let batch_any = combined.batch_find_any(&docs);
            let batch_first = combined.batch_find(&docs);
            for (i, text) in docs.iter().enumerate() {
                let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(text)).collect();
                expected.sort_by_key(|h| h.id);
                let first = expected
                    .iter()
                    .min_by_key(|h| (h.start, h.end, h.id))
                    .copied();
                let mut actual = combined.find_all(text);
                actual.sort_by_key(|h| h.id);
                assert_eq!(actual, expected, "{text:?}");
                assert_eq!(combined.find(text), first, "{text:?}");
                assert_eq!(batch_first[i], first, "{text:?}");
                for any in [combined.find_any(text), batch_any[i]] {
                    assert_eq!(any.is_some(), !expected.is_empty(), "{text:?}");
                    if let Some(id) = any {
                        assert!(expected.iter().any(|h| h.id == id), "{text:?}");
                    }
                }
                let mut ids = combined.match_ids(text);
                ids.sort_unstable();
                assert_eq!(
                    ids,
                    expected.iter().map(|h| h.id).collect::<Vec<_>>(),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn independent_literal_views_preserve_all_positions() {
    let rules = [
        (31, T::NONE, "alpha"),
        (4, T::NORMALIZE, "alpha"),
        (18, T::ROMANIZE, "zhong"),
        (9, T::EMOJI, "fire"),
    ];
    let combined = rules
        .iter()
        .fold(Matcher::builder(), |b, &(id, flags, word)| {
            b.add_literal(id, flags, word)
        })
        .build()
        .unwrap();
    let singles: Vec<_> = rules
        .iter()
        .map(|&(id, flags, word)| {
            Matcher::builder()
                .add_literal(id, flags, word)
                .build()
                .unwrap()
        })
        .collect();
    let crossing = format!("{}🔥\u{fe0f} 中{}", ".".repeat(63), ".".repeat(16384));
    for text in [
        "alpha ＡＬＰＨＡ 中 🔥",
        "中国",
        "中-国",
        "zhong guo",
        "中  国",
        &crossing,
        "",
    ] {
        let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(text)).collect();
        expected.sort_by_key(|h| h.id);
        let mut actual = combined.find_all(text);
        actual.sort_by_key(|h| h.id);
        assert_eq!(actual, expected, "{text:?}");
        assert_eq!(
            combined.find(text),
            expected
                .iter()
                .min_by_key(|h| (h.start, h.end, h.id))
                .copied(),
            "{text:?}"
        );
    }
}

#[test]
fn generated_separator_can_change_a_prefix_tie() {
    let matcher = Matcher::builder()
        .add_literal(5, T::NONE, "🔥")
        .add_literal(1, T::EMOJI, "fire ")
        .build()
        .unwrap();
    let text = format!("{}🔥{}", ".".repeat(60), "x".repeat(16384));
    let hit = matcher.find(&text).unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (1, 60, 64));
}

#[test]
fn mixed_view_late_veto_and_emoji_boundary_positions() {
    let rules = [
        (2, T::DELETE | T::ROMANIZE, "zhong guo"),
        (5, T::DELETE | T::ROMANIZE, "alpha&omega~veto"),
        (12, T::ROMANIZE, "zhong"),
        (3, T::EMOJI, "fire"),
        (7, T::NONE, "alpha"),
    ];
    let combined = rules
        .iter()
        .fold(Matcher::builder(), |b, &(id, flags, word)| {
            b.add_expression(id, flags, word)
        })
        .build()
        .unwrap();
    let singles: Vec<_> = rules
        .iter()
        .map(|&(id, flags, word)| {
            Matcher::builder()
                .add_expression(id, flags, word)
                .build()
                .unwrap()
        })
        .collect();
    for suffix in ["", " veto", "  veto"] {
        let text = format!(
            "{}🔥\u{fe0f} 中-国 alpha omega {}{suffix}",
            ".".repeat(63),
            " ".repeat(8192)
        );
        let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(&text)).collect();
        expected.sort_by_key(|h| h.id);
        let mut actual = combined.find_all(&text);
        actual.sort_by_key(|h| h.id);
        assert_eq!(actual, expected);
        assert_eq!(
            combined.find(&text),
            expected
                .iter()
                .min_by_key(|h| (h.start, h.end, h.id))
                .copied()
        );
    }
}

#[test]
fn transformed_literal_groups_match_independent_positions() {
    let groups = [
        vec![
            (30, T::DELETE, "ab"),
            (2, T::DELETE, "abc"),
            (8, T::DELETE, "bc"),
            (7, T::DELETE, "中国"),
            (41, T::DELETE, "ab"),
        ],
        vec![
            (30, T::NORMALIZE, "f"),
            (2, T::NORMALIZE, "ff"),
            (8, T::NORMALIZE, "ffi"),
            (7, T::NORMALIZE, "ABC"),
            (41, T::NORMALIZE, "ffi"),
        ],
        vec![
            (30, T::DELETE, "ab"),
            (2, T::DELETE, "abc"),
            (8, T::DELETE, "bc"),
            (7, T::NORMALIZE, "ffi"),
            (41, T::NORMALIZE, "ff"),
            (1, T::NONE, "ab"),
            (13, T::NONE, "中"),
        ],
    ];
    let long = format!("{}a-bc ﬃ 中国", "x".repeat(16383));
    let dense = "a-bc ﬃ 中国 abc ".repeat(700);
    let docs = [
        "",
        "none",
        "abc",
        "a-bc",
        "中，国",
        "中国",
        "ﬃ",
        "ＡＢＣ",
        "abc ﬃ a-b",
        "🙂ﬃ中，国",
        &long,
        &dense,
        "abc",
        "ﬃ",
    ];
    for rules in groups {
        let combined = rules
            .iter()
            .fold(Matcher::builder(), |b, &(id, flags, word)| {
                b.add_literal(id, flags, word)
            })
            .build()
            .unwrap();
        let singles: Vec<_> = rules
            .iter()
            .map(|&(id, flags, word)| {
                Matcher::builder()
                    .add_literal(id, flags, word)
                    .build()
                    .unwrap()
            })
            .collect();
        for _ in 0..2 {
            let batch_first = combined.batch_find(&docs);
            let batch_any = combined.batch_find_any(&docs);
            for (i, text) in docs.iter().enumerate() {
                let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(text)).collect();
                expected.sort_by_key(|h| h.id);
                let first = expected
                    .iter()
                    .min_by_key(|h| (h.start, h.end, h.id))
                    .copied();
                let mut hits = combined.find_all(text);
                hits.sort_by_key(|h| h.id);
                assert_eq!(hits, expected, "{text:?}");
                assert_eq!(combined.find(text), first, "{text:?}");
                assert_eq!(batch_first[i], first, "{text:?}");
                assert_eq!(combined.is_match(text), first.is_some(), "{text:?}");
                for any in [combined.find_any(text), batch_any[i]] {
                    assert_eq!(any.is_some(), first.is_some(), "{text:?}");
                    if let Some(id) = any {
                        assert!(expected.iter().any(|h| h.id == id), "{text:?}");
                    }
                }
                let mut ids = combined.match_ids(text);
                ids.sort_unstable();
                assert_eq!(
                    ids,
                    expected.iter().map(|h| h.id).collect::<Vec<_>>(),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn shift_and_word_budget_boundary_matches_reference() {
    for a_len in [31, 32] {
        let a = "a".repeat(a_len);
        let b = "b".repeat(32);
        let rules = [(9, a.as_str()), (1, b.as_str()), (4, a.as_str())];
        let combined = rules
            .iter()
            .fold(Matcher::builder(), |builder, &(id, word)| {
                builder.add_literal(id, T::DELETE, word)
            })
            .build()
            .unwrap();
        let singles: Vec<_> = rules
            .iter()
            .map(|&(id, word)| {
                Matcher::builder()
                    .add_literal(id, T::DELETE, word)
                    .build()
                    .unwrap()
            })
            .collect();
        let split = format!("{}，。！？{}", "a".repeat(15), "a".repeat(a_len - 15));
        let dense = format!("{split}{b}").repeat(200);
        for text in ["", "none", &a, &b, &split, &dense, "中，国"] {
            let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(text)).collect();
            expected.sort_by_key(|h| h.id);
            let mut actual = combined.find_all(text);
            actual.sort_by_key(|h| h.id);
            assert_eq!(actual, expected);
            assert_eq!(
                combined.find(text),
                expected
                    .iter()
                    .min_by_key(|h| (h.start, h.end, h.id))
                    .copied()
            );
        }
    }
}

#[test]
fn fused_shift_groups_respect_word_budget_and_deleted_punctuation() {
    for len in [31, 32] {
        let a = "a".repeat(len);
        let b = "b".repeat(32);
        let rules = [
            (9, T::DELETE, a.as_str()),
            (4, T::DELETE, a.as_str()),
            (2, T::DELETE, b.as_str()),
            (7, T::NORMALIZE, a.as_str()),
            (1, T::NORMALIZE, b.as_str()),
            (18, T::NONE, "raw"),
            (23, T::ROMANIZE_COMPACT, "zhong"),
        ];
        let combined = rules
            .iter()
            .fold(Matcher::builder(), |builder, &(id, flags, word)| {
                builder.add_literal(id, flags, word)
            })
            .build()
            .unwrap();
        let singles: Vec<_> = rules
            .iter()
            .map(|&(id, flags, word)| {
                Matcher::builder()
                    .add_literal(id, flags, word)
                    .build()
                    .unwrap()
            })
            .collect();
        let punct = format!("{}，。！？{}", "a".repeat(15), "a".repeat(len - 15));
        let dense = format!("{punct}{b}{a}").repeat(20);
        // Finishing the paired scan must still leave later groups to run.
        let tail = format!("raw {a}{b}{}中", "空".repeat(4096));
        for text in ["", "none", &a, &b, &punct, &dense, &tail] {
            let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(text)).collect();
            expected.sort_by_key(|h| h.id);
            let first = expected
                .iter()
                .min_by_key(|h| (h.start, h.end, h.id))
                .copied();
            let mut actual = combined.find_all(text);
            actual.sort_by_key(|h| h.id);
            assert_eq!(actual, expected);
            assert_eq!(combined.find(text), first);
            assert_eq!(combined.is_match(text), first.is_some());
            if let Some(id) = combined.find_any(text) {
                assert!(expected.iter().any(|h| h.id == id));
            } else {
                assert!(expected.is_empty());
            }
            let mut ids = combined.match_ids(text);
            ids.sort_unstable();
            assert_eq!(ids, expected.iter().map(|h| h.id).collect::<Vec<_>>());
        }
    }
}

#[test]
fn high_fanout_gate_preserves_earliest_proof_with_late_veto_and_counts() {
    let mut rules: Vec<(u32, String)> = (0..96)
        .map(|id| (id, format!("gate&item{id:03}~veto")))
        .collect();
    rules.extend([
        (100, "direct".into()),
        (101, "count{2,}&finish~veto".into()),
    ]);
    let combined = rules
        .iter()
        .fold(Matcher::builder(), |b, (id, expr)| {
            b.add_expression(*id, T::NONE, expr.as_str())
        })
        .build()
        .unwrap();
    let singles: Vec<_> = rules
        .iter()
        .map(|(id, expr)| {
            Matcher::builder()
                .add_expression(*id, T::NONE, expr.as_str())
                .build()
                .unwrap()
        })
        .collect();
    let late_veto = format!(
        "gate direct item007 count count finish {}veto",
        ".".repeat(8192)
    );
    let long = [
        format!("item007 direct {}gate", ".".repeat(8192)),
        format!("item007 direct {}gate veto", ".".repeat(8192)),
        format!("count direct {}count finish", ".".repeat(8192)),
        format!("gate item095 direct {}item007 gate", ".".repeat(8192)),
    ];
    for text in [
        "gate direct item007",
        "direct gate item007",
        "count direct finish count",
        "count direct finish",
        "gate item007 direct veto",
        "gate item095 gate item007 direct",
        &late_veto,
    ]
    .into_iter()
    .chain(long.iter().map(String::as_str))
    {
        let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(text)).collect();
        expected.sort_by_key(|h| h.id);
        let first = expected
            .iter()
            .min_by_key(|h| (h.start, h.end, h.id))
            .copied();
        let mut actual = combined.find_all(text);
        actual.sort_by_key(|h| h.id);
        assert_eq!(actual, expected);
        assert_eq!(combined.find(text), first);
    }
}

#[test]
fn a_single_veto_can_end_at_or_after_the_last_unchecked_hit() {
    let m = Matcher::builder()
        .add_expression(7, T::NONE, "针~终针")
        .build()
        .unwrap();
    let padding = "空".repeat(1400);
    for (prefix, tail, matches) in [
        ("针", "终针", false),
        ("针", "针终针", false),
        ("终针", "针", false),
        ("针", "针终", true),
        ("针", "文针", true),
        ("针", "a针", true),
    ] {
        let doc = format!("{prefix}{padding}{tail}");
        let first = m.find(&doc);
        assert_eq!(first.is_some(), matches, "{prefix} ... {tail}");
        assert_eq!(m.find_all(&doc), first.into_iter().collect::<Vec<_>>());
        if let Some(hit) = first {
            assert_eq!(hit.range(), 0.."针".len());
        }
    }
}

#[test]
fn general_rule_text_survives_gaps_in_sorted_input() {
    for skip_first in [false, true] {
        let mut builder = Matcher::builder().add_expression(12, T::NONE, "猫&dog");
        if skip_first {
            builder = builder.add_expression(1, T::NONE, "bad~bad");
        }
        let matcher = builder
            .add_literal(3, T::NONE, "α")
            .add_expression(5, T::NONE, "x~x")
            .add_literal(5, T::NONE, "x~x")
            .add_literal(5, T::NONE, "ignored")
            .add_expression(9, T::NONE, "z~z")
            .add_expression(15, T::NONE, "a~a")
            .build()
            .unwrap();
        for (id, text) in [(3, "α"), (5, "x~x"), (12, "猫&dog")] {
            assert_eq!(matcher.rule(id).unwrap().text, text);
        }
        for id in [1, 9, 15] {
            assert!(matcher.rule(id).is_none());
        }
        assert_eq!(matcher.match_ids("dog 猫"), [12]);
    }
}
