use matcher_rs::{MatcherError, ProcessType as Pt, RuleError, SimpleMatcher};

#[test]
fn delete_first_literal_keeps_original_offsets() {
    for (literal, text, expected) in [
        (
            "abc",
            format!("{}a-b-c{}abc", "x".repeat(63), "x".repeat(128)),
            Some("a-b-c"),
        ),
        (
            "中文",
            format!("世{}中-文{}中文", "x".repeat(63), "x".repeat(128)),
            Some("中-文"),
        ),
        ("中文", format!("{}中文", "x".repeat(128)), Some("中文")),
        ("中文", format!("{}中", "x".repeat(128)), None),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::DELETE, 1, literal)
            .build()
            .unwrap();
        let expected = expected.map(|value| {
            let start = text.find(value).unwrap();
            start..start + value.len()
        });
        let actual = matcher
            .find_first_match(&text)
            .map(|hit| hit.start..hit.end);
        assert_eq!(actual, expected, "{literal}: {text}");
    }
}

#[test]
fn literal_collection_preserves_existing_output_and_distinct_rules() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 1, "token")
        .add_word(Pt::NONE, 2, "token")
        .add_word(Pt::NONE, 3, "other")
        .add_word(Pt::NORMALIZE, 1, "token")
        .add_word(Pt::NORMALIZE, 4, "other")
        .build()
        .unwrap();
    for (text, expected) in [
        ("unrelated", vec![]),
        ("token token token", vec![1, 1, 2]),
        ("other token other token", vec![1, 1, 2, 3, 4]),
    ] {
        let mut output = matcher.process("token");
        let prefix: Vec<_> = output
            .iter()
            .map(|r| (r.word_id, r.word.to_string()))
            .collect();
        let start = output.len();
        matcher.process_into(text, &mut output);
        assert_eq!(
            prefix,
            output[..start]
                .iter()
                .map(|r| (r.word_id, r.word.to_string()))
                .collect::<Vec<_>>()
        );
        let mut ids: Vec<_> = output[start..].iter().map(|r| r.word_id).collect();
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }
}

#[test]
fn delete_literal_prefilter_preserves_matches() {
    for (literal, cases) in [
        (
            "abc",
            vec![
                (format!("abc{}", "x".repeat(128)), true),
                (format!("{}abc", "x".repeat(128)), true),
                (format!("c{}abc", "x".repeat(128)), true),
                (format!("{}a-b-c", "x".repeat(63)), true),
                (
                    format!("{}a-b-c{}abc", "x".repeat(63), "x".repeat(128)),
                    true,
                ),
                (format!("{}ab", "x".repeat(128)), false),
                ("c".repeat(128), false),
                ("x".repeat(128), false),
            ],
        ),
        (
            "abca",
            vec![
                (format!("{}a-b-c-a", "x".repeat(63)), true),
                (format!("{}aaabca", "x".repeat(128)), true),
                ("a".repeat(128), false),
            ],
        ),
        (
            "中文",
            vec![
                (format!("中文{}", "x".repeat(128)), true),
                (format!("文{}中-文", "x".repeat(128)), true),
                (format!("世{}中-文", "x".repeat(128)), true),
                (format!("{}中", "x".repeat(128)), false),
                (format!("文{}", "x".repeat(128)), false),
            ],
        ),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::DELETE, 1, literal)
            .build()
            .unwrap();
        for (text, expected) in cases {
            assert_eq!(matcher.is_match(&text), expected, "{literal}: {text}");
            assert_eq!(!matcher.process(&text).is_empty(), expected);
            assert_eq!(matcher.find_match(&text).is_some(), expected);
            assert_eq!(matcher.find_first_match(&text).is_some(), expected);
        }
    }
}

#[test]
fn queries_use_distinct_stop_conditions() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 20, "foo&baz")
        .add_word(Pt::NONE, 10, "bar")
        .add_word(Pt::NONE, 30, "fo~veto")
        .build()
        .unwrap();

    let input = "foo bar baz veto";
    let mut results: Vec<_> = matcher
        .process(input)
        .into_iter()
        .map(|hit| hit.word_id)
        .collect();
    results.sort_unstable();
    assert_eq!(results, [10, 20]);
    assert!(matcher.is_match(input));
    assert!(results.contains(&matcher.find_match(input).unwrap().word_id));
    let earliest = matcher.find_first_match(input).unwrap();
    assert_eq!(
        (earliest.result.word_id, (earliest.start..earliest.end)),
        (20, 0..11)
    );
    assert_eq!(
        matcher.batch_is_match(&[input, "", "unknown"]),
        [true, false, false]
    );
    assert_eq!(matcher.batch_process(&["", "bar"])[1][0].word_id, 10);
    assert_eq!(
        {
            let hits = matcher.batch_find_first_match(&["bar", ""]);
            let hit = hits[0].as_ref().unwrap();
            hit.start..hit.end
        },
        0..3
    );

    let mut reusable = matcher.process("bar");
    matcher.process_into("", &mut reusable);
    matcher.process_into(input, &mut reusable);
    assert_eq!(reusable.len(), 3);
    assert_eq!(reusable[0].word_id, 10);
}

#[test]
fn evidence_is_counted_once_per_segment_per_view() {
    for (process_type, rule, text, expected) in [
        (Pt::NONE, "x|x&x|x", "x", false),
        (Pt::NORMALIZE, "x|X&x|X", "Xx", true),
        (Pt::NONE, "aa&aa", "aaa", true),
        (Pt::NONE, "ab&b", "ab", true),
        (Pt::NONE, r"\ba|a\b&\ba|a\b", " a ", false),
        (Pt::NONE, r"\ba|a\b&\ba|a\b", " ab ba ", true),
        (Pt::NONE, r"\ba\b", "中a ", false),
        (Pt::NONE, r"\ba\b", "中 a ", true),
        (Pt::NONE, "x~veto~veto", "x veto", true),
        (Pt::NONE, "x~veto~veto", "x veto veto", false),
        (Pt::DELETE, "ab&a-b", "a-b", true),
        (Pt::DELETE, "ab~a-b", "a-b", false),
        (Pt::DELETE, "ab~a-b~a-b", "a-b", true),
        (Pt::DELETE, "x&x", "x!", false),
        (Pt::DELETE, "x&x", "x!x", true),
        (Pt::VARIANT_NORM | Pt::ROMANIZE, "x&x", "😀x", false),
        (Pt::NORMALIZE, "ff&ff", "ﬀ", false),
        (Pt::VARIANT_NORM | Pt::DELETE, "國語", "國！語", true),
        (Pt::DELETE | Pt::EMOJI_NORM, "fire", "🔥", true),
        (Pt::ROMANIZE_CHAR, "xian", "西安", true),
        (Pt::ROMANIZE, "xian", "西安", false),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(process_type, 1, rule)
            .build()
            .unwrap();
        let context = (process_type, rule, text);
        assert_eq!(matcher.is_match(text), expected, "{context:?}");
        assert_eq!(matcher.find_match(text).is_some(), expected, "{context:?}");
        assert_eq!(!matcher.process(text).is_empty(), expected, "{context:?}");
        assert_eq!(
            matcher.find_first_match(text).is_some(),
            expected,
            "{context:?}"
        );
    }
}

#[test]
fn delete_companion_views_can_prove_distinct_positive_segments() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 1, "ab&a-b")
        .build()
        .unwrap();
    let hit = matcher.find_first_match("a-b").unwrap();
    assert_eq!((hit.start..hit.end), 0..3);
    assert_eq!(matcher.batch_is_match(&["a-b", "ab"]), [true, false]);

    let repeated = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 2, "ab&ab&a-b")
        .build()
        .unwrap();
    assert!(!repeated.is_match("a-b"));
    assert!(repeated.is_match("a-b a-b"));

    let late_veto = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 3, "ab&a-b~x-y")
        .build()
        .unwrap();
    assert!(!late_veto.is_match("a-b x-y"));

    let combined = SimpleMatcher::builder()
        .add_word(Pt::DELETE | Pt::NORMALIZE, 4, "ab&a-b")
        .build()
        .unwrap();
    assert!(combined.is_match("A-B"));
}

#[test]
fn romanize_then_emoji_preserves_unmapped_emoji() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::ROMANIZE | Pt::EMOJI_NORM, 7, "grinning_face")
        .build()
        .unwrap();
    let text = "中😀 ";
    assert!(matcher.is_match(text));
    let hits = matcher.process(text);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        (hits[0].word_id, hits[0].word.as_ref()),
        (7, "grinning_face")
    );
    let first = matcher.find_first_match(text).unwrap();
    assert_eq!(first.result, hits[0]);
    assert_eq!(first.start..first.end, 3..7);
}

#[test]
fn transformed_proofs_use_original_utf8_offsets() {
    for (process_type, rule, text, range) in [
        (Pt::DELETE, "ab", "!中a-b", 4..7),
        (Pt::NORMALIZE, "ab", "!AB", 1..3),
        (Pt::DELETE | Pt::NORMALIZE, "ab", "!A-B", 1..4),
        (Pt::DELETE | Pt::NORMALIZE, "a-b", "!A-B", 1..4),
        (Pt::VARIANT_NORM | Pt::ROMANIZE, "guo", "😀國", 4..7),
        (Pt::ROMANIZE | Pt::EMOJI_NORM, "grinning_face", "中😀", 3..7),
        (Pt::ROMANIZE | Pt::EMOJI_NORM, "zhong&face", "中😀", 0..7),
        (Pt::NORMALIZE, "s&s", "😀ß", 4..6),
        (Pt::NORMALIZE, "1/4", "中¼", 3..5),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(process_type, 1, rule)
            .build()
            .unwrap();
        let hit = matcher.find_first_match(text).unwrap();
        assert_eq!(
            (hit.start..hit.end),
            range.clone(),
            "{process_type:?} {rule:?} {text:?}"
        );
        assert!(text.get(range).is_some());
    }
}

#[test]
fn stable_order_only_applies_to_positional_ties() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 1, "abc")
        .add_word(Pt::NONE, 8, "ab")
        .add_word(Pt::NORMALIZE, 4, "ab")
        .add_word(Pt::NONE, 7, "ab")
        .add_word(Pt::EMOJI_NORM, 7, "ab")
        .build()
        .unwrap();
    let hit = matcher.find_first_match("abc").unwrap();
    assert_eq!((hit.start..hit.end), 0..2);
    assert_eq!(hit.result.word_id, 7);
    assert_eq!(matcher.process("abc").len(), 5);
}

#[test]
fn builder_replaces_ids_and_reports_invalid_rules() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NORMALIZE, 3, "old")
        .add_word(Pt::NORMALIZE | Pt::NONE, 3, "new")
        .build()
        .unwrap();
    assert!(!matcher.is_match("OLD"));
    assert!(matcher.is_match("NEW"));
    let error = SimpleMatcher::builder()
        .add_word(Pt::NONE, 1, "a||b")
        .build()
        .err()
        .unwrap();
    assert!(matches!(
        error,
        MatcherError::InvalidRule {
            id: 1,
            reason: RuleError::EmptyAlternative
        }
    ));
    assert!(matches!(
        SimpleMatcher::builder()
            .add_word(Pt::empty(), 2, "x")
            .build(),
        Err(MatcherError::InvalidProcessType { .. })
    ));
    assert!(matches!(
        SimpleMatcher::builder()
            .add_word(Pt::NONE, 1, "~bad")
            .build(),
        Err(MatcherError::InvalidRule {
            id: 1,
            reason: RuleError::MissingPositiveSegment
        })
    ));
}

#[test]
fn reused_state_does_not_cross_inputs_or_threads() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NORMALIZE, 1, "x&x~veto")
        .add_word(Pt::NONE, 2, "k")
        .build()
        .unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..128 {
                    assert_eq!(
                        {
                            let hit = matcher.find_first_match("x X").unwrap();
                            hit.start..hit.end
                        },
                        0..3
                    );
                    assert_eq!(matcher.find_match("x X veto k").unwrap().word_id, 2);
                    assert!(matcher.process("x X veto").is_empty());
                    assert!(matcher.find_first_match("x").is_none());
                }
            });
        }
    });
}

#[test]
fn transformed_literal_probe_and_fallback_agree_with_full_search() {
    for (process, pattern, original_match, noise) in [
        (Pt::ROMANIZE, "zhong", "中", "無"),
        (Pt::DELETE, "xxy", "xx-y", "-"),
        (Pt::NORMALIZE, "ababac", "ＡＢＡＢＡＢＡＣ", "z"),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(process, 1, pattern)
            .build()
            .unwrap();
        for text in [
            format!("{original_match}{}", noise.repeat(400)),
            format!("{}{original_match}", noise.repeat(63)),
            format!("{}{original_match}", noise.repeat(400)),
            noise.repeat(400),
        ] {
            let exhaustive = !matcher.process(&text).is_empty();
            assert_eq!(matcher.is_match(&text), exhaustive, "{process:?} {text:?}");
            assert_eq!(matcher.find_first_match(&text).is_some(), exhaustive);
        }
    }
}

#[test]
fn transformed_literals_match_across_input_lengths() {
    for (process, pattern, witness, noise) in [
        (Pt::VARIANT_NORM | Pt::ROMANIZE, "yi", "異", "😂"),
        (Pt::DELETE | Pt::NORMALIZE, "ab", "Ａ\0Ｂ", "Ａ"),
        (Pt::ROMANIZE | Pt::EMOJI_NORM, "grinning_face", "😀", "◕"),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(process, 1, pattern)
            .build()
            .unwrap();
        let prefix = noise.repeat(4096);
        for (text, expected) in [
            (format!("{witness}{}", "x".repeat(8192)), true),
            (format!("{prefix}{witness}"), true),
            (prefix, false),
        ] {
            assert_eq!(matcher.is_match(&text), expected, "{process:?}");
            assert_eq!(!matcher.process(&text).is_empty(), expected);
            assert_eq!(matcher.find_match(&text).is_some(), expected);
            assert_eq!(matcher.find_first_match(&text).is_some(), expected);
        }
    }
}

#[test]
fn shared_literal_thresholds_and_vetoes_survive_dense_hits() {
    let mut builder = SimpleMatcher::builder();
    for id in 0..64 {
        let rule = match id % 4 {
            0 => "token",
            1 => "token&token&other",
            2 => "other~token~token~token",
            _ => "token|other&token|other",
        };
        builder = builder.add_word(Pt::NONE, id, rule);
    }
    let matcher = builder.build().unwrap();
    for (suffix, tokens, others) in [
        ("", 0, 0),
        ("token", 1, 0),
        ("other", 0, 1),
        ("token other", 1, 1),
        ("token token other", 2, 1),
        ("token token token other", 3, 1),
    ] {
        let text = format!("{}{suffix}", " ".repeat(70));
        let expected: Vec<_> = (0..64)
            .filter(|id| match id % 4 {
                0 => tokens > 0,
                1 => tokens >= 2 && others > 0,
                2 => others > 0 && tokens < 3,
                _ => tokens + others >= 2,
            })
            .collect();
        let mut actual: Vec<_> = matcher
            .process(&text)
            .iter()
            .map(|hit| hit.word_id)
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{suffix:?}");
        assert_eq!(matcher.is_match(&text), !expected.is_empty());
        assert_eq!(matcher.find_match(&text).is_some(), !expected.is_empty());
        assert_eq!(
            matcher.find_first_match(&text).is_some(),
            !expected.is_empty()
        );
    }
}

#[test]
fn mixed_literal_rules_preserve_positions_and_reuse_output() {
    let mut builder = SimpleMatcher::builder();
    for key in 0..12 {
        for subscriber in 0..10 {
            builder = builder.add_word(
                Pt::NONE,
                100 + key * 10 + subscriber,
                format!("word-{key:02}!"),
            );
        }
    }
    let matcher = builder
        .add_word(Pt::NONE, 1, "abc|bc")
        .add_word(Pt::DELETE, 2, "ab|a-b")
        .add_word(Pt::NORMALIZE, 3, "ff|ss")
        .add_word(Pt::ROMANIZE | Pt::EMOJI_NORM, 4, "zhong|grinning_face")
        .build()
        .unwrap();
    for text in [
        "",
        "no hit",
        "abc a-b",
        "😀中ß",
        "中¼ﬀ",
        " word-02! word-02! word-11!",
        "😀 word-01! a-b abc 中",
    ] {
        let hits = matcher.process(text);
        assert_eq!(matcher.is_match(text), !hits.is_empty());
        match matcher.find_match(text) {
            Some(hit) => assert!(hits.contains(&hit)),
            None => assert!(hits.is_empty()),
        }
        if let Some(first) = matcher.find_first_match(text) {
            assert!(hits.contains(&first.result));
            assert!(text.get(first.start..first.end).is_some());
        } else {
            assert!(hits.is_empty());
        }
        let mut reused = matcher.process("abc");
        let initial_len = reused.len();
        matcher.process_into(text, &mut reused);
        assert_eq!(reused.len(), initial_len + hits.len());
    }
}

#[test]
fn projected_positions_preserve_expansions_and_delete_ties() {
    let romanize = SimpleMatcher::builder()
        .add_word(Pt::ROMANIZE, 7, "ong")
        .build()
        .unwrap();
    for (text, expected) in [
        (format!("中{}", "x".repeat(90)), Some(0..3)),
        (
            format!("{}中{}", "x".repeat(63), "x".repeat(90)),
            Some(63..66),
        ),
        ("x".repeat(200), None),
    ] {
        assert_eq!(
            romanize
                .find_first_match(&text)
                .map(|hit| hit.start..hit.end),
            expected
        );
    }
    let delete = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 9, "ab")
        .add_word(Pt::NONE, 10, "a-b")
        .build()
        .unwrap();
    let text = format!("a-b{}", "x".repeat(80));
    let hit = delete.find_first_match(&text).unwrap();
    assert_eq!((hit.result.word_id, hit.start..hit.end), (10, 0..3));
    let late = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 1, "ab")
        .build()
        .unwrap();
    let text = format!("{}a-b{}", "x".repeat(62), "!".repeat(90));
    let hit = late.find_first_match(&text).unwrap();
    assert_eq!(hit.start..hit.end, 62..65);
}

#[test]
fn same_id_in_distinct_process_types_keeps_both_rules() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 7, "ab")
        .add_word(Pt::NORMALIZE, 7, "ab")
        .add_word(Pt::NONE, 8, "ab")
        .build()
        .unwrap();
    let mut ids: Vec<_> = matcher
        .process("ab")
        .iter()
        .map(|hit| hit.word_id)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, [7, 7, 8]);
    let first = matcher.find_first_match("ab").unwrap();
    assert_eq!((first.start, first.end, first.result.word_id), (0, 2, 7));
}

#[test]
fn single_raw_literal_proves_each_rule_once_on_long_input() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 7, "aba")
        .build()
        .unwrap();

    for text in [
        format!("{}ababa{}", "x".repeat(80), "x".repeat(80)),
        format!("{}aba", "x".repeat(256)),
        format!("aba{}", "aba".repeat(100)),
    ] {
        let hits = matcher.process(&text);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].word_id, 7);
        assert!(matcher.is_match(&text));
        assert_eq!(matcher.find_match(&text).unwrap().word_id, 7);
    }
    let miss = "x".repeat(256);
    assert!(matcher.process(&miss).is_empty());
    assert!(!matcher.is_match(&miss));
}

#[test]
fn literal_queries_agree_for_fused_and_delete_views() {
    for (pipeline, input) in [
        (Pt::DELETE, "a-b-c"),
        (Pt::VARIANT_NORM | Pt::NORMALIZE, "ＡＢＣ"),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(pipeline, 7, "abc")
            .add_word(Pt::NONE, 8, "other")
            .build()
            .unwrap();
        for (text, expected) in [
            (format!("{input}{}", "x".repeat(9000)), Some(0..input.len())),
            (
                format!("{}{input}{}", "x".repeat(61), "x".repeat(9000)),
                Some(61..61 + input.len()),
            ),
            ("x".repeat(9000), None),
        ] {
            let hits = matcher.process(&text);
            assert_eq!(hits.len(), usize::from(expected.is_some()));
            if let Some(hit) = hits.first() {
                assert_eq!(hit.word_id, 7);
            }
            assert_eq!(matcher.is_match(&text), expected.is_some());
            assert_eq!(
                matcher.find_match(&text).map(|hit| hit.word_id),
                expected.as_ref().map(|_| 7)
            );
            let first = matcher.find_first_match(&text);
            assert_eq!(
                first.as_ref().map(|hit| hit.result.word_id),
                expected.as_ref().map(|_| 7)
            );
            assert_eq!(first.map(|hit| hit.start..hit.end), expected);
        }
    }
}

#[test]
fn positional_literal_order_handles_equal_and_different_widths() {
    let equal = SimpleMatcher::builder()
        .add_word(Pt::NONE, 2, "ab")
        .add_word(Pt::NONE, 1, "ab")
        .add_word(Pt::NONE, 3, "cd")
        .add_word(Pt::NORMALIZE, 4, "ab")
        .build()
        .unwrap();
    let hit = equal.find_first_match("xxabcd").unwrap();
    assert_eq!((hit.result.word_id, hit.start..hit.end), (1, 2..4));

    let different = SimpleMatcher::builder()
        .add_word(Pt::NONE, 1, "abcd")
        .add_word(Pt::NONE, 2, "bc")
        .build()
        .unwrap();
    let hit = different.find_first_match("abcd").unwrap();
    assert_eq!((hit.result.word_id, hit.start..hit.end), (1, 0..4));
}

#[test]
fn positional_expansion_compares_hits_with_the_same_source_range() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NORMALIZE, 1, "i")
        .add_word(Pt::NORMALIZE, 2, "f")
        .build()
        .unwrap();
    let hit = matcher.find_first_match("ﬃ").unwrap();
    assert_eq!((hit.result.word_id, hit.start..hit.end), (1, 0..3));
}

#[test]
fn compound_positions_keep_later_and_overlapping_evidence() {
    for (pipeline, rule, prefix, expected) in [
        // Both short hits and c arrive before the longer hit starting at zero.
        (Pt::NONE, "b|abbcdefgh&b|abbcdefgh&c", "abbcdefgh", 0..9),
        (Pt::NONE, "aa&aa&b", "aaab", 0..4),
        // The two f hits and the i hit project to the same source scalar.
        (Pt::NORMALIZE, "f|i&f|i&z", "ﬃz", 0..4),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(pipeline, 42, rule)
            .build()
            .unwrap();
        for suffix in [String::new(), "x".repeat(16_384)] {
            let text = format!("{prefix}{suffix}");
            let hit = matcher.find_first_match(&text).unwrap();
            assert_eq!(
                (hit.result.word_id, hit.start..hit.end),
                (42, expected.clone())
            );
        }
    }
}

#[test]
fn delete_views_preserve_matches_and_positions() {
    for (rule, text, expected) in [
        ("abc", "abc", Some(0..3)),
        ("abc", "a-b-c", Some(0..5)),
        ("abc", "a-b-c xx abc", Some(0..5)),
        ("abc", "xxxxabc", Some(4..7)),
        ("abc", "a-b-x", None),
        ("a-b", "a-b", Some(0..3)),
        ("a-b", "ab", None),
        (r"\babc\b", "xabc abc", Some(5..8)),
        ("abc&abc", "abc abc", Some(0..7)),
        ("abc~veto", "a-b-c veto", None),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::DELETE, 7, rule)
            .build()
            .unwrap();
        assert_eq!(matcher.is_match(text), expected.is_some(), "{rule}: {text}");
        assert_eq!(matcher.find_match(text).is_some(), expected.is_some());
        assert_eq!(matcher.process(text).len(), usize::from(expected.is_some()));
        assert_eq!(
            matcher.find_first_match(text).map(|hit| hit.start..hit.end),
            expected
        );
    }
}

#[test]
fn delete_compound_and_competing_rules_keep_identity() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 7, "abc")
        .add_word(Pt::DELETE, 8, "a-b")
        .add_word(Pt::DELETE | Pt::NORMALIZE, 9, "abc")
        .add_word(Pt::NONE, 10, "abc")
        .build()
        .unwrap();
    let mut ids: Vec<_> = matcher
        .process("a-b-c abc")
        .iter()
        .map(|hit| hit.word_id)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, [7, 8, 9, 10]);
    let first = matcher.find_first_match("a-b-c abc").unwrap();
    assert_eq!((first.result.word_id, first.start, first.end), (8, 0, 3));
}

#[test]
fn callbacks_deduplicate_stop_and_restore_after_unwind() {
    for compound in [false, true] {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::NONE, 7, if compound { "ab&cd~veto" } else { "ab|cd" })
            .add_word(Pt::NONE, 8, "ab")
            .add_word(Pt::NORMALIZE, 7, "ab")
            .build()
            .unwrap();
        let text = "ab cd ab cd";
        let mut ids = Vec::new();
        assert!(!matcher.for_each_match(text, |hit| {
            ids.push(hit.word_id);
            false
        }));
        ids.sort_unstable();
        assert_eq!(ids, [7, 7, 8]);
        let mut count = 0;
        assert!(matcher.for_each_match(text, |_| {
            count += 1;
            true
        }));
        assert_eq!(count, 1);
        assert!(!matcher.for_each_match("unrelated", |_| panic!("unexpected match")));
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            matcher.for_each_match(text, |_| panic!("callback failed"));
        }));
        assert!(panic.is_err());
        assert!(matcher.is_match(text));
        assert_eq!(matcher.process(text).len(), 3);
    }
}

#[test]
fn sole_literal_group_preserves_registrations_and_original_expressions() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 7, "a-b")
        .add_word(Pt::NONE, 7, "old")
        .add_word(Pt::NONE, 7, "a-b|a-b")
        .add_word(Pt::NONE, 99, "a-b")
        .build()
        .unwrap();
    let text = "中a-b a-b";
    let first = matcher.find_first_match(text).unwrap();
    assert_eq!((first.start, first.end), (3, 6));
    assert_eq!(first.result.word, "a-b|a-b");
    let expected = [(7, "a-b"), (7, "a-b|a-b"), (99, "a-b")];
    let mut results = matcher.process(text);
    matcher.process_into("old", &mut results);
    let mut callbacks = Vec::new();
    assert!(!matcher.for_each_match(text, |r| {
        callbacks.push(r);
        false
    }));
    for hits in [results, callbacks] {
        let mut actual: Vec<_> = hits.iter().map(|r| (r.word_id, r.word.as_ref())).collect();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}

#[test]
fn literal_fanout_callback_stops_after_exactly_k_rules() {
    let mut builder = SimpleMatcher::builder();
    for id in 0..10_000 {
        builder = builder.add_word(Pt::NONE, id, "token");
    }
    let matcher = builder.build().unwrap();
    for k in [1, 8, 4096, 10_000, 10_001] {
        let mut seen = std::collections::HashSet::new();
        let stopped = matcher.for_each_match("token token token", |hit| {
            assert!(seen.insert(hit.word_id));
            seen.len() == k
        });
        assert_eq!(seen.len(), k.min(10_000));
        assert_eq!(stopped, k <= 10_000);
    }
    assert!(!matcher.for_each_match("missing", |_| panic!("unexpected match")));
}

#[test]
fn raw_dictionary_sizes_preserve_unique_results() {
    for size in [63_u32, 64, 65] {
        for duplicate in [false, true] {
            let id = |index: u32| {
                if index == size - 1 {
                    u32::MAX
                } else {
                    1_000 + index * 7_919
                }
            };
            let mut builder = SimpleMatcher::builder();
            for index in 0..size {
                builder = builder.add_word(Pt::NONE, id(index), format!("word-{index:03}!"));
            }
            if duplicate {
                builder = builder.add_word(Pt::NONE, 42, format!("word-{:03}!", size - 1));
            }
            let matcher = builder.build().unwrap();
            let last = format!("word-{:03}!", size - 1);
            let dense = (0..size)
                .map(|index| format!("word-{index:03}! "))
                .collect::<String>()
                .repeat(3);
            let sparse = format!("{last} {last} {last}");
            let mut all: Vec<_> = (0..size).map(id).collect();
            let mut last_ids = vec![u32::MAX];
            if duplicate {
                all.push(42);
                last_ids.push(42);
            }
            all.sort_unstable();
            last_ids.sort_unstable();

            for (text, expected) in [
                (&dense[..], &all[..]),
                (&sparse[..], &last_ids[..]),
                ("miss", &[]),
            ] {
                let mut hits = Vec::new();
                assert!(!matcher.for_each_match(text, |hit| {
                    hits.push(hit.word_id);
                    false
                }));
                hits.sort_unstable();
                assert_eq!(hits, expected, "size={size}, duplicate={duplicate}");

                let mut output = matcher.process(&sparse);
                let prefix: Vec<_> = output
                    .iter()
                    .map(|hit| (hit.word_id, hit.word.to_string()))
                    .collect();
                matcher.process_into(text, &mut output);
                let actual_prefix: Vec<_> = output[..prefix.len()]
                    .iter()
                    .map(|hit| (hit.word_id, hit.word.to_string()))
                    .collect();
                assert_eq!(actual_prefix, prefix);
                let mut appended: Vec<_> = output[prefix.len()..]
                    .iter()
                    .map(|hit| hit.word_id)
                    .collect();
                appended.sort_unstable();
                assert_eq!(appended, expected);

                let mut count = 0;
                let stopped = matcher.for_each_match(text, |_| {
                    count += 1;
                    true
                });
                assert_eq!(count, usize::from(!expected.is_empty()));
                assert_eq!(stopped, !expected.is_empty());
            }
        }
    }
}

#[test]
fn transformed_queries_preserve_source_ranges_and_append() {
    for (process, rule, text, expected) in [
        (
            Pt::NORMALIZE,
            "needle",
            "a NEEDLE here".to_owned(),
            Some(2..8),
        ),
        (Pt::NORMALIZE, "needle", "a sample here".to_owned(), None),
        (
            Pt::NORMALIZE,
            "needle",
            format!("{}needle", "plain text ".repeat(100)),
            Some(1100..1106),
        ),
        (
            Pt::NORMALIZE,
            "needle",
            format!("{}NEEDLE{}", "X".repeat(62), "X".repeat(128)),
            Some(62..68),
        ),
        (
            Pt::NORMALIZE,
            "ffi",
            format!("ﬃ{}", " FILLER".repeat(100)),
            Some(0..3),
        ),
        (
            Pt::NORMALIZE,
            "ffi",
            format!("{}ﬃ", "X".repeat(63)),
            Some(63..66),
        ),
        (
            Pt::NORMALIZE,
            "needle",
            format!("{}ＮＥＥＤＬＥ", "plain ASCII ".repeat(100)),
            Some(1200..1218),
        ),
        (Pt::DELETE, "abc", "xxa-b-c".to_owned(), Some(2..7)),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(process, 7, rule)
            .build()
            .unwrap();
        let hits = matcher.process(&text);
        assert_eq!(hits.len(), usize::from(expected.is_some()));
        assert_eq!(matcher.is_match(&text), expected.is_some());
        assert_eq!(matcher.find_match(&text).is_some(), expected.is_some());
        assert_eq!(
            matcher
                .find_first_match(&text)
                .map(|hit| hit.start..hit.end),
            expected
        );
        let mut callback_ids = Vec::new();
        assert!(!matcher.for_each_match(&text, |hit| {
            callback_ids.push(hit.word_id);
            false
        }));
        assert_eq!(
            callback_ids,
            hits.iter().map(|hit| hit.word_id).collect::<Vec<_>>()
        );
        let mut output = matcher.process("NEEDLE ﬃ a-b-c");
        let prefix: Vec<_> = output.iter().map(|hit| hit.word_id).collect();
        matcher.process_into(&text, &mut output);
        assert_eq!(
            output[..prefix.len()]
                .iter()
                .map(|hit| hit.word_id)
                .collect::<Vec<_>>(),
            prefix
        );
        assert_eq!(
            output[prefix.len()..]
                .iter()
                .map(|hit| hit.word_id)
                .collect::<Vec<_>>(),
            callback_ids
        );
    }
}

#[test]
fn normalized_alternatives_and_vetoes_agree_across_queries() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NORMALIZE, 1, "needle|ffi")
        .add_word(Pt::NORMALIZE, 2, "needle|ffi&beta~veto")
        .add_word(Pt::NORMALIZE, 3, r"\bneedle\b")
        .build()
        .unwrap();
    for (text, expected) in [
        ("NEEDLE BETA", vec![1, 2, 3]),
        ("ﬃ BETA", vec![1, 2]),
        ("ﬃ BETA VETO", vec![1]),
        ("xNEEDLEx", vec![1]),
        ("nothing", vec![]),
    ] {
        let mut ids: Vec<_> = matcher
            .process(text)
            .iter()
            .map(|hit| hit.word_id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, expected);
        assert_eq!(matcher.is_match(text), !ids.is_empty());
        assert_eq!(matcher.find_match(text).is_some(), !ids.is_empty());
        assert_eq!(matcher.find_first_match(text).is_some(), !ids.is_empty());
        let mut callback_ids = Vec::new();
        assert!(!matcher.for_each_match(text, |hit| {
            callback_ids.push(hit.word_id);
            false
        }));
        callback_ids.sort_unstable();
        assert_eq!(callback_ids, ids);
    }
}

#[test]
fn transformed_literal_groups_agree_for_every_pipeline() {
    let texts = [
        format!("needle{}", " filler".repeat(640)),
        format!("{}needle", " filler".repeat(640)),
        format!("{}needle{}", " ".repeat(61), "x".repeat(4_096)),
        format!("{}ﬃ{}", "x".repeat(63), "x".repeat(4_096)),
        format!("{}中文😀", " filler".repeat(640)),
        " unrelated".repeat(640),
    ];
    for bits in 1u8..64 {
        // The six transformation flags occupy bits 1 through 6.
        let process = Pt::from_bits_retain(bits << 1);
        let matcher = SimpleMatcher::builder()
            .add_word(process, 1, "needle|ffi")
            .add_word(process, 2, "中文|zhong")
            .add_word(process, 3, "grinning_face|ab")
            .build()
            .unwrap();
        for text in &texts {
            let hits = matcher.process(text);
            assert_eq!(matcher.is_match(text), !hits.is_empty(), "{process:?}");
            let found = matcher.find_match(text);
            assert_eq!(found.is_some(), !hits.is_empty(), "{process:?}");
            if let Some(found) = found {
                assert!(
                    hits.iter().any(|hit| hit.word_id == found.word_id),
                    "{process:?}: {found:?}"
                );
            }
        }
    }
}

#[test]
fn transformed_prefix_cannot_prove_boundaries_or_ignore_late_vetoes() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NORMALIZE, 1, r"\bneedle\b")
        .add_word(Pt::NORMALIZE, 2, "alpha&beta~veto")
        .build()
        .unwrap();
    for (text, expected) in [
        (
            format!("{}NEEDLEs{}", " ".repeat(58), " filler".repeat(640)),
            false,
        ),
        (format!("ALPHA BETA{} VETO", " filler".repeat(640)), false),
        (format!("ALPHA BETA{}", " filler".repeat(640)), true),
        (format!("{} NEEDLE", " filler".repeat(640)), true),
    ] {
        let hits = matcher.process(&text);
        assert_eq!(!hits.is_empty(), expected);
        assert_eq!(matcher.is_match(&text), expected);
        assert_eq!(matcher.find_match(&text).is_some(), expected);
    }
}

#[test]
fn dense_positive_proofs_finish_without_duplicates() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 1, "alpha&beta")
        .add_word(Pt::NONE, 2, "xx&xx")
        .add_word(Pt::NONE, 3, "gamma&delta")
        .build()
        .unwrap();
    let dense = "alpha beta xx xx gamma delta ".repeat(100);
    for (text, expected) in [
        ("alpha beta xx gamma delta", vec![1, 3]),
        (dense.as_str(), vec![1, 2, 3]),
        ("alpha beta xx gamma delta", vec![1, 3]),
        (dense.as_str(), vec![1, 2, 3]),
        ("nothing", vec![]),
    ] {
        let mut output = matcher.process("xx xx");
        let prefix_len = output.len();
        matcher.process_into(text, &mut output);
        assert_eq!(output[0].word_id, 2);
        let mut ids: Vec<_> = output[prefix_len..].iter().map(|hit| hit.word_id).collect();
        ids.sort_unstable();
        assert_eq!(ids, expected);
        let mut callbacks = Vec::new();
        assert!(!matcher.for_each_match(text, |hit| {
            callbacks.push(hit.word_id);
            false
        }));
        callbacks.sort_unstable();
        assert_eq!(callbacks, expected);
    }
}

#[test]
fn delete_views_keep_distinct_proofs_and_late_vetoes() {
    let positive = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 1, "ab&ab")
        .add_word(Pt::DELETE, 2, "tail&end")
        .build()
        .unwrap();
    for (text, expected) in [
        ("ab ab t-ail", vec![1]),
        ("ab ab t-ail end", vec![1, 2]),
        ("ab ab t-ail", vec![1]),
    ] {
        let mut ids: Vec<_> = positive
            .process(text)
            .iter()
            .map(|hit| hit.word_id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }

    let veto = SimpleMatcher::builder()
        .add_word(Pt::DELETE, 1, "ab&cd~xy")
        .add_word(Pt::DELETE, 2, "tail&end")
        .build()
        .unwrap();
    for (text, expected) in [
        ("ab cd tail end", vec![1, 2]),
        ("ab cd tail end x-y", vec![2]),
    ] {
        let mut ids: Vec<_> = veto.process(text).iter().map(|hit| hit.word_id).collect();
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }
}

#[test]
fn raw_vetoes_preserve_query_results_at_scan_boundaries() {
    fn check(matcher: &SimpleMatcher, text: &str, expected: Option<std::ops::Range<usize>>) {
        assert_eq!(matcher.is_match(text), expected.is_some());
        assert_eq!(
            matcher.find_match(text).map(|hit| hit.word_id),
            expected.as_ref().map(|_| 7)
        );
        assert_eq!(
            matcher.find_first_match(text).map(|hit| hit.start..hit.end),
            expected
        );
        let hits = matcher.process(text);
        assert_eq!(hits.len(), usize::from(expected.is_some()));
        let mut callbacks = Vec::new();
        assert!(!matcher.for_each_match(text, |hit| {
            callbacks.push(hit.word_id);
            false
        }));
        assert_eq!(
            callbacks,
            hits.iter().map(|hit| hit.word_id).collect::<Vec<_>>()
        );
        assert_eq!(matcher.for_each_match(text, |_| true), expected.is_some());
        let mut output = matcher.process("alpha beta aa");
        let prefix: Vec<_> = output.iter().map(|hit| hit.word_id).collect();
        matcher.process_into(text, &mut output);
        let ids: Vec<_> = output.iter().map(|hit| hit.word_id).collect();
        assert_eq!(ids, [prefix, callbacks].concat());
    }

    let build = |rule: &str| {
        SimpleMatcher::builder()
            .add_word(Pt::NONE, 7, rule)
            .build()
            .unwrap()
    };
    let sparse = build("needle~否决");
    let text = format!("needle{}", "同".repeat(4096));
    check(&sparse, &text, Some(0..6));
    check(&sparse, &format!("{text}否决"), None);
    let raw = build("alpha&beta~veto");
    let dense = "alpha beta ".repeat(1000);
    check(&raw, &dense, Some(0..10));
    check(&raw, &format!("{dense}veto"), None);
    check(&raw, &format!("veto{dense}"), None);
    let guarded = build(r"alpha&beta~\bveto\b");
    let threshold = build("alpha&beta~veto~veto");
    let multiple = build("alpha&beta~veto~stop");
    for length in [32, 4095, 4096, 4097] {
        let text = |tail: &str| {
            format!(
                "😀alpha beta{}{}",
                " ".repeat(length - 14 - tail.len()),
                tail
            )
        };
        check(&raw, &text(""), Some(4..14));
        check(&raw, &text("veto"), None);
        check(&guarded, &text("veto"), None);
        check(&guarded, &text("vetoes"), Some(4..14));
        check(&threshold, &text("veto"), Some(4..14));
        check(&threshold, &text("veto veto"), None);
        check(&multiple, &text("stop"), None);
        check(&multiple, &text("veto"), None);
    }
    let overlap = build("aa&aa~veto");
    for suffix in ["", &" ".repeat(4096)] {
        check(&overlap, &format!("😀aaa{suffix}"), Some(4..7));
        check(&overlap, &format!("😀aaa{suffix}veto"), None);
        check(&overlap, &format!("😀aa{suffix}"), None);
    }
    let shared_id = SimpleMatcher::builder()
        .add_word(Pt::NONE, 7, "alpha&beta~veto")
        .add_word(Pt::NORMALIZE, 7, "alpha&beta")
        .build()
        .unwrap();
    assert_eq!(shared_id.process("😀alpha beta").len(), 2);
    let text = format!("😀alpha beta{}veto", " ".repeat(4096));
    assert_eq!(shared_id.process(&text).len(), 1);
    assert_eq!(
        shared_id
            .find_first_match(&text)
            .map(|hit| hit.start..hit.end),
        Some(4..14)
    );
}
