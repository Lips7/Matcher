use matcher_rs::{Matcher, MatcherError, RuleError, Transform as Pt};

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
        let matcher = Matcher::builder()
            .add_expression(1, Pt::DELETE, literal)
            .build()
            .unwrap();
        let expected = expected.map(|value| {
            let start = text.find(value).unwrap();
            start..start + value.len()
        });
        let actual = matcher.find(&text).map(|hit| hit.start..hit.end);
        assert_eq!(actual, expected, "{literal}: {text}");
    }
}

#[test]
fn literal_collection_preserves_existing_output_and_distinct_rules() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NONE, "token")
        .add_expression(2, Pt::NONE, "token")
        .add_expression(3, Pt::NONE, "other")
        .add_expression(5, Pt::NORMALIZE, "token")
        .add_expression(4, Pt::NORMALIZE, "other")
        .build()
        .unwrap();
    for (text, expected) in [
        ("unrelated", vec![]),
        ("token token token", vec![1, 2, 5]),
        ("other token other token", vec![1, 2, 3, 4, 5]),
    ] {
        let mut output = matcher.match_ids("token");
        let prefix: Vec<_> = output
            .iter()
            .map(|r| (*r, matcher.rule(*r).unwrap().text.to_owned()))
            .collect();
        let start = output.len();
        matcher.match_ids_into(text, &mut output);
        assert_eq!(
            prefix,
            output[..start]
                .iter()
                .map(|r| (*r, matcher.rule(*r).unwrap().text.to_owned()))
                .collect::<Vec<_>>()
        );
        let mut ids: Vec<_> = output[start..].to_vec();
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
        let matcher = Matcher::builder()
            .add_expression(1, Pt::DELETE, literal)
            .build()
            .unwrap();
        for (text, expected) in cases {
            assert_eq!(matcher.is_match(&text), expected, "{literal}: {text}");
            assert_eq!(!matcher.match_ids(&text).is_empty(), expected);
            assert_eq!(matcher.find_any(&text).is_some(), expected);
            assert_eq!(matcher.find(&text).is_some(), expected);
        }
    }
}

#[test]
fn queries_use_distinct_stop_conditions() {
    let matcher = Matcher::builder()
        .add_expression(20, Pt::NONE, "foo&baz")
        .add_expression(10, Pt::NONE, "bar")
        .add_expression(30, Pt::NONE, "fo~veto")
        .build()
        .unwrap();

    let input = "foo bar baz veto";
    let mut results: Vec<_> = matcher.match_ids(input);
    results.sort_unstable();
    assert_eq!(results, [10, 20]);
    assert!(matcher.is_match(input));
    assert!(results.contains(&matcher.find_any(input).unwrap()));
    let earliest = matcher.find(input).unwrap();
    assert_eq!((earliest.id, (earliest.start..earliest.end)), (20, 0..11));
    assert_eq!(
        matcher.batch_is_match(&[input, "", "unknown"]),
        [true, false, false]
    );
    assert_eq!(matcher.batch_match_ids(&["", "bar"])[1][0], 10);
    assert_eq!(
        {
            let hits = matcher.batch_find(&["bar", ""]);
            let hit = hits[0].as_ref().unwrap();
            hit.start..hit.end
        },
        0..3
    );

    let mut reusable = matcher.match_ids("bar");
    matcher.match_ids_into("", &mut reusable);
    matcher.match_ids_into(input, &mut reusable);
    assert_eq!(reusable.len(), 3);
    assert_eq!(reusable[0], 10);
}

#[test]
fn evidence_is_counted_once_per_segment_per_view() {
    for (transform, rule, text, expected) in [
        (Pt::NONE, "x|x{2,}", "x", false),
        (Pt::NORMALIZE, "x|X{2,}", "Xx", true),
        (Pt::NONE, "aa{2,}", "aaa", true),
        (Pt::NONE, "ab&b", "ab", true),
        (Pt::NONE, r"\ba|a\b{2,}", " a ", false),
        (Pt::NONE, r"\ba|a\b{2,}", " ab ba ", true),
        (Pt::NONE, r"\ba\b", "中a ", false),
        (Pt::NONE, r"\ba\b", "中 a ", true),
        (Pt::NONE, "x&veto{0,1}", "x veto", true),
        (Pt::NONE, "x&veto{0,1}", "x veto veto", false),
        (Pt::DELETE, "ab&a-b", "a-b", true),
        (Pt::DELETE, "ab~a-b", "a-b", false),
        (Pt::DELETE, "ab&a-b{0,1}", "a-b", true),
        (Pt::DELETE, "x{2,}", "x!", false),
        (Pt::DELETE, "x{2,}", "x!x", true),
        (Pt::VARIANT | Pt::ROMANIZE, "x{2,}", "😀x", false),
        (Pt::NORMALIZE, "ff{2,}", "ﬀ", false),
        (Pt::VARIANT | Pt::DELETE, "國語", "國！語", true),
        (Pt::DELETE | Pt::EMOJI, "fire", "🔥", true),
        (Pt::ROMANIZE_COMPACT, "xian", "西安", true),
        (Pt::ROMANIZE, "xian", "西安", false),
    ] {
        let matcher = Matcher::builder()
            .add_expression(1, transform, rule)
            .build()
            .unwrap();
        let context = (transform, rule, text);
        assert_eq!(matcher.is_match(text), expected, "{context:?}");
        assert_eq!(matcher.find_any(text).is_some(), expected, "{context:?}");
        assert_eq!(!matcher.match_ids(text).is_empty(), expected, "{context:?}");
        assert_eq!(matcher.find(text).is_some(), expected, "{context:?}");
    }
}

#[test]
fn delete_companion_views_can_prove_distinct_positive_segments() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::DELETE, "ab&a-b")
        .build()
        .unwrap();
    let hit = matcher.find("a-b").unwrap();
    assert_eq!((hit.start..hit.end), 0..3);
    assert_eq!(matcher.batch_is_match(&["a-b", "ab"]), [true, false]);

    let repeated = Matcher::builder()
        .add_expression(2, Pt::DELETE, "ab{2,}&a-b")
        .build()
        .unwrap();
    assert!(!repeated.is_match("a-b"));
    assert!(repeated.is_match("a-b a-b"));

    let late_veto = Matcher::builder()
        .add_expression(3, Pt::DELETE, "ab&a-b~x-y")
        .build()
        .unwrap();
    assert!(!late_veto.is_match("a-b x-y"));

    let combined = Matcher::builder()
        .add_expression(4, Pt::DELETE | Pt::NORMALIZE, "ab&a-b")
        .build()
        .unwrap();
    assert!(combined.is_match("A-B"));
}

#[test]
fn romanize_then_emoji_preserves_unmapped_emoji() {
    let matcher = Matcher::builder()
        .add_expression(7, Pt::ROMANIZE | Pt::EMOJI, "grinning_face")
        .build()
        .unwrap();
    let text = "中😀 ";
    assert!(matcher.is_match(text));
    let hits = matcher.match_ids(text);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        (hits[0], matcher.rule(hits[0]).unwrap().text),
        (7, "grinning_face")
    );
    let first = matcher.find(text).unwrap();
    assert_eq!(first.id, hits[0]);
    assert_eq!(first.start..first.end, 3..7);
}

#[test]
fn transformed_proofs_use_original_utf8_offsets() {
    for (transform, rule, text, range) in [
        (Pt::DELETE, "ab", "!中a-b", 4..7),
        (Pt::NORMALIZE, "ab", "!AB", 1..3),
        (Pt::DELETE | Pt::NORMALIZE, "ab", "!A-B", 1..4),
        (Pt::DELETE | Pt::NORMALIZE, "a-b", "!A-B", 1..4),
        (Pt::VARIANT | Pt::ROMANIZE, "guo", "😀國", 4..7),
        (Pt::ROMANIZE | Pt::EMOJI, "grinning_face", "中😀", 3..7),
        (Pt::ROMANIZE | Pt::EMOJI, "zhong&face", "中😀", 0..7),
        (Pt::NORMALIZE, "s{2,}", "😀ß", 4..6),
        (Pt::NORMALIZE, "1⁄4", "中¼", 3..5),
    ] {
        let matcher = Matcher::builder()
            .add_expression(1, transform, rule)
            .build()
            .unwrap();
        let hit = matcher.find(text).unwrap();
        assert_eq!(
            (hit.start..hit.end),
            range.clone(),
            "{transform:?} {rule:?} {text:?}"
        );
        assert!(text.get(range).is_some());
    }
}

#[test]
fn stable_order_only_applies_to_positional_ties() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NONE, "abc")
        .add_expression(8, Pt::NONE, "ab")
        .add_expression(4, Pt::NORMALIZE, "ab")
        .add_expression(7, Pt::NONE, "ab")
        .add_expression(9, Pt::EMOJI, "ab")
        .build()
        .unwrap();
    let hit = matcher.find("abc").unwrap();
    assert_eq!((hit.start..hit.end), 0..2);
    assert_eq!(hit.id, 4);
    assert_eq!(matcher.match_ids("abc").len(), 5);
}

#[test]
fn builder_reports_invalid_rules_if_none_survive() {
    let error = Matcher::builder()
        .add_expression(1, Pt::NONE, "a||b")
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
        Matcher::builder()
            .add_expression(2, Pt::ROMANIZE | Pt::ROMANIZE_COMPACT, "x")
            .build(),
        Err(MatcherError::InvalidTransform { .. })
    ));
    assert!(matches!(
        Matcher::builder()
            .add_expression(1, Pt::NONE, "~bad")
            .build(),
        Err(MatcherError::InvalidRule {
            id: 1,
            reason: RuleError::MissingPositiveSegment
        })
    ));
}

#[test]
fn reused_state_does_not_cross_inputs_or_threads() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NORMALIZE, "x{2,}~veto")
        .add_expression(2, Pt::NONE, "k")
        .build()
        .unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..128 {
                    assert_eq!(
                        {
                            let hit = matcher.find("x X").unwrap();
                            hit.start..hit.end
                        },
                        0..3
                    );
                    assert_eq!(matcher.find_any("x X veto k").unwrap(), 2);
                    assert!(matcher.match_ids("x X veto").is_empty());
                    assert!(matcher.find("x").is_none());
                }
            });
        }
    });
}

#[test]
fn transformed_literal_probe_and_fallback_agree_with_full_search() {
    for (transform, pattern, original_match, noise) in [
        (Pt::ROMANIZE, "zhong", "中", "無"),
        (Pt::DELETE, "xxy", "xx-y", "-"),
        (Pt::NORMALIZE, "ababac", "ＡＢＡＢＡＢＡＣ", "z"),
    ] {
        let matcher = Matcher::builder()
            .add_expression(1, transform, pattern)
            .build()
            .unwrap();
        for text in [
            format!("{original_match}{}", noise.repeat(400)),
            format!("{}{original_match}", noise.repeat(63)),
            format!("{}{original_match}", noise.repeat(400)),
            noise.repeat(400),
        ] {
            let exhaustive = !matcher.match_ids(&text).is_empty();
            assert_eq!(
                matcher.is_match(&text),
                exhaustive,
                "{transform:?} {text:?}"
            );
            assert_eq!(matcher.find(&text).is_some(), exhaustive);
        }
    }
}

#[test]
fn transformed_literals_match_across_input_lengths() {
    for (transform, pattern, witness, noise) in [
        (Pt::VARIANT | Pt::ROMANIZE, "yi", "異", "😂"),
        (Pt::DELETE | Pt::NORMALIZE, "ab", "Ａ\0Ｂ", "Ａ"),
        (Pt::ROMANIZE | Pt::EMOJI, "grinning_face", "😀", "◕"),
    ] {
        let matcher = Matcher::builder()
            .add_expression(1, transform, pattern)
            .build()
            .unwrap();
        let prefix = noise.repeat(4096);
        for (text, expected) in [
            (format!("{witness}{}", "x".repeat(8192)), true),
            (format!("{prefix}{witness}"), true),
            (prefix, false),
        ] {
            assert_eq!(matcher.is_match(&text), expected, "{transform:?}");
            assert_eq!(!matcher.match_ids(&text).is_empty(), expected);
            assert_eq!(matcher.find_any(&text).is_some(), expected);
            assert_eq!(matcher.find(&text).is_some(), expected);
        }
    }
}

#[test]
fn shared_literal_thresholds_and_vetoes_survive_dense_hits() {
    let mut builder = Matcher::builder();
    for id in 0..64 {
        let rule = match id % 4 {
            0 => "token",
            1 => "token{2,}&other",
            2 => "other&token{0,2}",
            _ => "token|other{2,}",
        };
        builder = builder.add_expression(id, Pt::NONE, rule);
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
        let mut actual: Vec<_> = matcher.match_ids(&text);
        actual.sort_unstable();
        assert_eq!(actual, expected, "{suffix:?}");
        assert_eq!(matcher.is_match(&text), !expected.is_empty());
        assert_eq!(matcher.find_any(&text).is_some(), !expected.is_empty());
        assert_eq!(matcher.find(&text).is_some(), !expected.is_empty());
    }
}

#[test]
fn mixed_literal_rules_preserve_positions_and_reuse_output() {
    let mut builder = Matcher::builder();
    for key in 0..12 {
        for subscriber in 0..10 {
            builder = builder.add_expression(
                100 + key * 10 + subscriber,
                Pt::NONE,
                format!("word-{key:02}!"),
            );
        }
    }
    let matcher = builder
        .add_expression(1, Pt::NONE, "abc|bc")
        .add_expression(2, Pt::DELETE, "ab|a-b")
        .add_expression(3, Pt::NORMALIZE, "ff|ss")
        .add_expression(4, Pt::ROMANIZE | Pt::EMOJI, "zhong|grinning_face")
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
        let hits = matcher.match_ids(text);
        assert_eq!(matcher.is_match(text), !hits.is_empty());
        match matcher.find_any(text) {
            Some(hit) => assert!(hits.contains(&hit)),
            None => assert!(hits.is_empty()),
        }
        if let Some(first) = matcher.find(text) {
            assert!(hits.contains(&first.id));
            assert!(text.get(first.start..first.end).is_some());
        } else {
            assert!(hits.is_empty());
        }
        let mut reused = matcher.match_ids("abc");
        let initial_len = reused.len();
        matcher.match_ids_into(text, &mut reused);
        assert_eq!(reused.len(), initial_len + hits.len());
    }
}

#[test]
fn projected_positions_preserve_expansions_and_delete_ties() {
    let romanize = Matcher::builder()
        .add_expression(7, Pt::ROMANIZE, "ong")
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
        assert_eq!(romanize.find(&text).map(|hit| hit.start..hit.end), expected);
    }
    let delete = Matcher::builder()
        .add_expression(9, Pt::DELETE, "ab")
        .add_expression(10, Pt::NONE, "a-b")
        .build()
        .unwrap();
    let text = format!("a-b{}", "x".repeat(80));
    let hit = delete.find(&text).unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (9, 0..3));
    let late = Matcher::builder()
        .add_expression(1, Pt::DELETE, "ab")
        .build()
        .unwrap();
    let text = format!("{}a-b{}", "x".repeat(62), "!".repeat(90));
    let hit = late.find(&text).unwrap();
    assert_eq!(hit.start..hit.end, 62..65);
}

#[test]
fn same_expression_in_distinct_transforms_keeps_both_rules() {
    let matcher = Matcher::builder()
        .add_expression(7, Pt::NONE, "ab")
        .add_expression(9, Pt::NORMALIZE, "ab")
        .add_expression(8, Pt::NONE, "ab")
        .build()
        .unwrap();
    let mut ids: Vec<_> = matcher.match_ids("ab");
    ids.sort_unstable();
    assert_eq!(ids, [7, 8, 9]);
    let first = matcher.find("ab").unwrap();
    assert_eq!((first.start, first.end, first.id), (0, 2, 7));
}

#[test]
fn single_raw_literal_proves_each_rule_once_on_long_input() {
    let matcher = Matcher::builder()
        .add_expression(7, Pt::NONE, "aba")
        .build()
        .unwrap();

    for text in [
        format!("{}ababa{}", "x".repeat(80), "x".repeat(80)),
        format!("{}aba", "x".repeat(256)),
        format!("aba{}", "aba".repeat(100)),
    ] {
        let hits = matcher.match_ids(&text);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0], 7);
        assert!(matcher.is_match(&text));
        assert_eq!(matcher.find_any(&text).unwrap(), 7);
    }
    let miss = "x".repeat(256);
    assert!(matcher.match_ids(&miss).is_empty());
    assert!(!matcher.is_match(&miss));
}

#[test]
fn literal_queries_agree_for_fused_and_delete_views() {
    for (pipeline, input) in [
        (Pt::DELETE, "a-b-c"),
        (Pt::VARIANT | Pt::NORMALIZE, "ＡＢＣ"),
    ] {
        let matcher = Matcher::builder()
            .add_expression(7, pipeline, "abc")
            .add_expression(8, Pt::NONE, "other")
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
            let hits = matcher.match_ids(&text);
            assert_eq!(hits.len(), usize::from(expected.is_some()));
            if let Some(hit) = hits.first() {
                assert_eq!(*hit, 7);
            }
            assert_eq!(matcher.is_match(&text), expected.is_some());
            assert_eq!(matcher.find_any(&text), expected.as_ref().map(|_| 7));
            let first = matcher.find(&text);
            assert_eq!(
                first.as_ref().map(|hit| hit.id),
                expected.as_ref().map(|_| 7)
            );
            assert_eq!(first.map(|hit| hit.start..hit.end), expected);
        }
    }
}

#[test]
fn positional_literal_order_handles_equal_and_different_widths() {
    let equal = Matcher::builder()
        .add_expression(2, Pt::NONE, "ab")
        .add_expression(1, Pt::NONE, "ab")
        .add_expression(3, Pt::NONE, "cd")
        .add_expression(4, Pt::NORMALIZE, "ab")
        .build()
        .unwrap();
    let hit = equal.find("xxabcd").unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (1, 2..4));

    let different = Matcher::builder()
        .add_expression(1, Pt::NONE, "abcd")
        .add_expression(2, Pt::NONE, "bc")
        .build()
        .unwrap();
    let hit = different.find("abcd").unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (1, 0..4));
}

#[test]
fn positional_expansion_compares_hits_with_the_same_source_range() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NORMALIZE, "i")
        .add_expression(2, Pt::NORMALIZE, "f")
        .build()
        .unwrap();
    let hit = matcher.find("ﬃ").unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (1, 0..3));
}

#[test]
fn compound_positions_keep_later_and_overlapping_evidence() {
    for (pipeline, rule, prefix, expected) in [
        // Both short hits and c arrive before the longer hit starting at zero.
        (Pt::NONE, "b|abbcdefgh{2,}&c", "abbcdefgh", 0..9),
        (Pt::NONE, "aa{2,}&b", "aaab", 0..4),
        // The two f hits and the i hit project to the same source scalar.
        (Pt::NORMALIZE, "f|i{2,}&z", "ﬃz", 0..4),
    ] {
        let matcher = Matcher::builder()
            .add_expression(42, pipeline, rule)
            .build()
            .unwrap();
        for suffix in [String::new(), "x".repeat(16_384)] {
            let text = format!("{prefix}{suffix}");
            let hit = matcher.find(&text).unwrap();
            assert_eq!((hit.id, hit.start..hit.end), (42, expected.clone()));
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
        ("abc{2,}", "abc abc", Some(0..7)),
        ("abc~veto", "a-b-c veto", None),
    ] {
        let matcher = Matcher::builder()
            .add_expression(7, Pt::DELETE, rule)
            .build()
            .unwrap();
        assert_eq!(matcher.is_match(text), expected.is_some(), "{rule}: {text}");
        assert_eq!(matcher.find_any(text).is_some(), expected.is_some());
        assert_eq!(
            matcher.match_ids(text).len(),
            usize::from(expected.is_some())
        );
        assert_eq!(matcher.find(text).map(|hit| hit.start..hit.end), expected);
    }
}

#[test]
fn delete_compound_and_competing_rules_keep_identity() {
    let matcher = Matcher::builder()
        .add_expression(7, Pt::DELETE, "abc")
        .add_expression(8, Pt::DELETE, "a-b")
        .add_expression(9, Pt::DELETE | Pt::NORMALIZE, "abc")
        .add_expression(10, Pt::NONE, "abc")
        .build()
        .unwrap();
    let mut ids: Vec<_> = matcher.match_ids("a-b-c abc");
    ids.sort_unstable();
    assert_eq!(ids, [7, 8, 9, 10]);
    let first = matcher.find("a-b-c abc").unwrap();
    assert_eq!((first.id, first.start, first.end), (8, 0, 3));
}

#[test]
fn sole_literal_group_preserves_registrations_and_original_expressions() {
    let matcher = Matcher::builder()
        .add_expression(6, Pt::DELETE, "a-b")
        .add_expression(7, Pt::NONE, "a-b|a-b")
        .add_expression(99, Pt::NONE, "a-b")
        .build()
        .unwrap();
    let text = "中a-b a-b";
    let first = matcher.find(text).unwrap();
    assert_eq!((first.start, first.end), (3, 6));
    assert_eq!(first.id, 6);
    let expected = [(6, "a-b"), (7, "a-b|a-b"), (99, "a-b")];
    let mut results = matcher.match_ids(text);
    matcher.match_ids_into("old", &mut results);
    let positions: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
    for hits in [results, positions] {
        let mut actual: Vec<_> = hits
            .iter()
            .map(|r| (*r, matcher.rule(*r).unwrap().text))
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}

#[test]
fn literal_fanout_emits_one_proof_per_rule() {
    let mut builder = Matcher::builder();
    for id in 0..10_000 {
        builder = builder.add_expression(id, Pt::NONE, "token");
    }
    let matcher = builder.build().unwrap();
    let hits = matcher.find_all("token token token");
    assert_eq!(hits.len(), 10000);
    assert!(hits.iter().all(|hit| hit.range() == (0..5)));
    assert_eq!(
        hits.iter()
            .map(|h| h.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        10000
    );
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
            let mut builder = Matcher::builder();
            for index in 0..size {
                builder = builder.add_expression(id(index), Pt::NONE, format!("word-{index:03}!"));
            }
            if duplicate {
                builder = builder.add_expression(42, Pt::NONE, format!("word-{:03}!", size - 1));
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
                let mut hits: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
                hits.sort_unstable();
                assert_eq!(hits, expected, "size={size}, duplicate={duplicate}");

                let mut output = matcher.match_ids(&sparse);
                let prefix: Vec<_> = output
                    .iter()
                    .map(|hit| (*hit, matcher.rule(*hit).unwrap().text.to_owned()))
                    .collect();
                matcher.match_ids_into(text, &mut output);
                let actual_prefix: Vec<_> = output[..prefix.len()]
                    .iter()
                    .map(|hit| (*hit, matcher.rule(*hit).unwrap().text.to_owned()))
                    .collect();
                assert_eq!(actual_prefix, prefix);
                let mut appended: Vec<_> = output[prefix.len()..].to_vec();
                appended.sort_unstable();
                assert_eq!(appended, expected);

                assert_eq!(matcher.find_any(text).is_some(), !expected.is_empty());
            }
        }
    }
}

#[test]
fn transformed_queries_preserve_source_ranges_and_append() {
    for (transform, rule, text, expected) in [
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
        let matcher = Matcher::builder()
            .add_expression(7, transform, rule)
            .build()
            .unwrap();
        let hits = matcher.match_ids(&text);
        assert_eq!(hits.len(), usize::from(expected.is_some()));
        assert_eq!(matcher.is_match(&text), expected.is_some());
        assert_eq!(matcher.find_any(&text).is_some(), expected.is_some());
        assert_eq!(matcher.find(&text).map(|hit| hit.start..hit.end), expected);
        let position_ids: Vec<_> = matcher.find_all(&text).into_iter().map(|h| h.id).collect();
        assert_eq!(position_ids, hits.to_vec());
        let mut output = matcher.match_ids("NEEDLE ﬃ a-b-c");
        let prefix: Vec<_> = output.to_vec();
        matcher.match_ids_into(&text, &mut output);
        assert_eq!(output[..prefix.len()].to_vec(), prefix);
        assert_eq!(output[prefix.len()..].to_vec(), position_ids);
    }
}

#[test]
fn normalized_alternatives_and_vetoes_agree_across_queries() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NORMALIZE, "needle|ffi")
        .add_expression(2, Pt::NORMALIZE, "needle|ffi&beta~veto")
        .add_expression(3, Pt::NORMALIZE, r"\bneedle\b")
        .build()
        .unwrap();
    for (text, expected) in [
        ("NEEDLE BETA", vec![1, 2, 3]),
        ("ﬃ BETA", vec![1, 2]),
        ("ﬃ BETA VETO", vec![1]),
        ("xNEEDLEx", vec![1]),
        ("nothing", vec![]),
    ] {
        let mut ids: Vec<_> = matcher.match_ids(text);
        ids.sort_unstable();
        assert_eq!(ids, expected);
        assert_eq!(matcher.is_match(text), !ids.is_empty());
        assert_eq!(matcher.find_any(text).is_some(), !ids.is_empty());
        assert_eq!(matcher.find(text).is_some(), !ids.is_empty());
        let mut position_ids: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
        position_ids.sort_unstable();
        assert_eq!(position_ids, ids);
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
    for bits in 1u16..512 {
        // Exercise every nonempty subset of the nine stages.
        let Ok(transform) = Pt::checked(bits) else {
            continue;
        };
        let matcher = Matcher::builder()
            .add_expression(1, transform, "needle|ffi")
            .add_expression(2, transform, "中文|zhong")
            .add_expression(3, transform, "grinning_face|ab")
            .build()
            .unwrap();
        for text in &texts {
            let hits = matcher.match_ids(text);
            assert_eq!(matcher.is_match(text), !hits.is_empty(), "{transform:?}");
            let found = matcher.find_any(text);
            assert_eq!(found.is_some(), !hits.is_empty(), "{transform:?}");
            if let Some(found) = found {
                assert!(hits.contains(&found), "{transform:?}: {found:?}");
            }
        }
    }
}

#[test]
fn transformed_prefix_cannot_prove_boundaries_or_ignore_late_vetoes() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NORMALIZE, r"\bneedle\b")
        .add_expression(2, Pt::NORMALIZE, "alpha&beta~veto")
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
        let hits = matcher.match_ids(&text);
        assert_eq!(!hits.is_empty(), expected);
        assert_eq!(matcher.is_match(&text), expected);
        assert_eq!(matcher.find_any(&text).is_some(), expected);
    }
}

#[test]
fn dense_positive_proofs_finish_without_duplicates() {
    let matcher = Matcher::builder()
        .add_expression(1, Pt::NONE, "alpha&beta")
        .add_expression(2, Pt::NONE, "xx{2,}")
        .add_expression(3, Pt::NONE, "gamma&delta")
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
        let mut output = matcher.match_ids("xx xx");
        let prefix_len = output.len();
        matcher.match_ids_into(text, &mut output);
        assert_eq!(output[0], 2);
        let mut ids: Vec<_> = output[prefix_len..].to_vec();
        ids.sort_unstable();
        assert_eq!(ids, expected);
        let mut positions: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
        positions.sort_unstable();
        assert_eq!(positions, expected);
    }
}

#[test]
fn delete_views_keep_distinct_proofs_and_late_vetoes() {
    let positive = Matcher::builder()
        .add_expression(1, Pt::DELETE, "ab{2,}")
        .add_expression(2, Pt::DELETE, "tail&end")
        .build()
        .unwrap();
    for (text, expected) in [
        ("ab ab t-ail", vec![1]),
        ("ab ab t-ail end", vec![1, 2]),
        ("ab ab t-ail", vec![1]),
    ] {
        let mut ids: Vec<_> = positive.match_ids(text);
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }

    let veto = Matcher::builder()
        .add_expression(1, Pt::DELETE, "ab&cd~xy")
        .add_expression(2, Pt::DELETE, "tail&end")
        .build()
        .unwrap();
    for (text, expected) in [
        ("ab cd tail end", vec![1, 2]),
        ("ab cd tail end x-y", vec![2]),
    ] {
        let mut ids: Vec<_> = veto.match_ids(text);
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }
}

#[test]
fn raw_vetoes_preserve_query_results_at_scan_boundaries() {
    fn check(matcher: &Matcher, text: &str, expected: Option<std::ops::Range<usize>>) {
        assert_eq!(matcher.is_match(text), expected.is_some());
        assert_eq!(matcher.find_any(text), expected.as_ref().map(|_| 7));
        assert_eq!(matcher.find(text).map(|hit| hit.start..hit.end), expected);
        let hits = matcher.match_ids(text);
        assert_eq!(hits.len(), usize::from(expected.is_some()));
        let positions: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
        assert_eq!(positions, hits.to_vec());
        assert_eq!(matcher.find_any(text).is_some(), expected.is_some());
        let mut output = matcher.match_ids("alpha beta aa");
        let prefix: Vec<_> = output.to_vec();
        matcher.match_ids_into(text, &mut output);
        let ids: Vec<_> = output.to_vec();
        assert_eq!(ids, [prefix, positions].concat());
    }

    let build = |rule: &str| {
        Matcher::builder()
            .add_expression(7, Pt::NONE, rule)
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
    let threshold = build("alpha&beta&veto{0,1}");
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
    let overlap = build("aa{2,}~veto");
    for suffix in ["", &" ".repeat(4096)] {
        check(&overlap, &format!("😀aaa{suffix}"), Some(4..7));
        check(&overlap, &format!("😀aaa{suffix}veto"), None);
        check(&overlap, &format!("😀aa{suffix}"), None);
    }
    let shared_terms = Matcher::builder()
        .add_expression(7, Pt::NONE, "alpha&beta~veto")
        .add_expression(8, Pt::NORMALIZE, "alpha&beta")
        .build()
        .unwrap();
    assert_eq!(shared_terms.match_ids("😀alpha beta").len(), 2);
    let text = format!("😀alpha beta{}veto", " ".repeat(4096));
    assert_eq!(shared_terms.match_ids(&text).len(), 1);
    assert_eq!(
        shared_terms.find(&text).map(|hit| hit.start..hit.end),
        Some(4..14)
    );
}
