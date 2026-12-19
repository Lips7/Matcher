use matcher_rs::{MatcherError, ProcessType as Pt, RuleError, SimpleMatcher};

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
