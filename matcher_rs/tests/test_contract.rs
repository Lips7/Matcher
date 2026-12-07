use matcher_rs::{BuildError, Matcher, ProcessType as Pt, RuleError};

#[test]
fn queries_use_distinct_stop_conditions() {
    let matcher = Matcher::builder()
        .rule(Pt::NONE, 20, "foo&baz")
        .rule(Pt::NONE, 10, "bar")
        .rule(Pt::NONE, 30, "fo~veto")
        .build()
        .unwrap();

    let input = "foo bar baz veto";
    let mut results: Vec<_> = matcher
        .process(input)
        .into_iter()
        .map(|hit| hit.id)
        .collect();
    results.sort_unstable();
    assert_eq!(results, [10, 20]);
    assert!(matcher.is_match(input));
    assert!(results.contains(&matcher.find_match(input).unwrap().id));
    let earliest = matcher.find_first_match(input).unwrap();
    assert_eq!((earliest.rule.id, earliest.range), (20, 0..11));
    assert_eq!(
        matcher.batch_is_match(&[input, "", "unknown"]),
        [true, false, false]
    );
    assert_eq!(matcher.batch_process(&["", "bar"])[1][0].id, 10);
    assert_eq!(
        matcher.batch_find_first_match(&["bar", ""])[0]
            .as_ref()
            .unwrap()
            .range,
        0..3
    );

    let mut reusable = matcher.process("bar");
    matcher.process_into("", &mut reusable);
    matcher.process_into(input, &mut reusable);
    assert_eq!(reusable.len(), 3);
    assert_eq!(reusable[0].id, 10);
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
        let matcher = Matcher::builder()
            .rule(process_type, 1, rule)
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
    let matcher = Matcher::builder()
        .rule(Pt::DELETE, 1, "ab&a-b")
        .build()
        .unwrap();
    let hit = matcher.find_first_match("a-b").unwrap();
    assert_eq!(hit.range, 0..3);
    assert_eq!(matcher.batch_is_match(&["a-b", "ab"]), [true, false]);

    let repeated = Matcher::builder()
        .rule(Pt::DELETE, 2, "ab&ab&a-b")
        .build()
        .unwrap();
    assert!(!repeated.is_match("a-b"));
    assert!(repeated.is_match("a-b a-b"));

    let late_veto = Matcher::builder()
        .rule(Pt::DELETE, 3, "ab&a-b~x-y")
        .build()
        .unwrap();
    assert!(!late_veto.is_match("a-b x-y"));

    let combined = Matcher::builder()
        .rule(Pt::DELETE | Pt::NORMALIZE, 4, "ab&a-b")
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
        let matcher = Matcher::builder()
            .rule(process_type, 1, rule)
            .build()
            .unwrap();
        let hit = matcher.find_first_match(text).unwrap();
        assert_eq!(
            hit.range,
            range.clone(),
            "{process_type:?} {rule:?} {text:?}"
        );
        assert!(text.get(range).is_some());
    }
}

#[test]
fn stable_order_only_applies_to_positional_ties() {
    let matcher = Matcher::builder()
        .rule(Pt::NONE, 1, "abc")
        .rule(Pt::NONE, 8, "ab")
        .rule(Pt::NORMALIZE, 4, "ab")
        .rule(Pt::NONE, 7, "ab")
        .rule(Pt::EMOJI_NORM, 7, "ab")
        .build()
        .unwrap();
    let hit = matcher.find_first_match("abc").unwrap();
    assert_eq!(hit.range, 0..2);
    assert_eq!((hit.rule.process_type, hit.rule.id), (Pt::NONE, 7));
    assert_eq!(matcher.process("abc").len(), 5);
}

#[test]
fn builder_replaces_ids_and_reports_invalid_rules() {
    let matcher = Matcher::builder()
        .rule(Pt::NORMALIZE, 3, "old")
        .rule(Pt::NORMALIZE | Pt::NONE, 3, "new")
        .build()
        .unwrap();
    assert!(!matcher.is_match("OLD"));
    assert!(matcher.is_match("NEW"));
    let error = Matcher::builder()
        .rule(Pt::NONE, 1, "a||b")
        .build()
        .err()
        .unwrap();
    assert!(matches!(
        error,
        BuildError::InvalidRule {
            id: 1,
            reason: RuleError::EmptyAlternative
        }
    ));
    assert!(matches!(
        Matcher::builder().rule(Pt::empty(), 2, "x").build(),
        Err(BuildError::InvalidProcessType { id: 2, .. })
    ));
    assert!(matches!(
        Matcher::builder().rule(Pt::NONE, 1, "~bad").build(),
        Err(BuildError::InvalidRule {
            reason: RuleError::MissingPositiveSegment,
            ..
        })
    ));
}

#[test]
fn reused_state_does_not_cross_inputs_or_threads() {
    let matcher = Matcher::builder()
        .rule(Pt::NORMALIZE, 1, "x&x~veto")
        .rule(Pt::NONE, 2, "k")
        .build()
        .unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..128 {
                    assert_eq!(matcher.find_first_match("x X").unwrap().range, 0..3);
                    assert_eq!(matcher.find_match("x X veto k").unwrap().id, 2);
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
        let matcher = Matcher::builder()
            .rule(process, 1, pattern)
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

#[cfg(feature = "_bench")]
#[test]
fn fused_transform_literal_probe_matches_fixed_plan_and_exact_projection() {
    for (process, pattern, witness, expanding_scalar) in [
        (Pt::VARIANT_NORM | Pt::ROMANIZE, "yi", "異", "😂"),
        (Pt::DELETE | Pt::NORMALIZE, "ab", "Ａ\0Ｂ", "Ａ"),
        (Pt::ROMANIZE | Pt::EMOJI_NORM, "grinning_face", "😀", "◕"),
    ] {
        let production = Matcher::builder()
            .rule(process, 1, pattern)
            .build()
            .unwrap();
        let fixed = Matcher::builder()
            .rule(process, 1, pattern)
            .with_fixed_plan()
            .build()
            .unwrap();
        let expanding_prefix = expanding_scalar.repeat(4096);
        for (text, expected) in [
            (format!("{witness}{}", "x".repeat(8192)), true),
            (format!("{expanding_prefix}{witness}"), true),
            (expanding_prefix, false),
        ] {
            let exact = !production.process(&text).is_empty();
            assert_eq!(exact, expected, "{process:?} {text:?}");
            assert_eq!(production.is_match(&text), exact, "{process:?} {text:?}");
            assert_eq!(fixed.is_match(&text), exact, "{process:?} {text:?}");
        }
    }
}

#[cfg(feature = "_bench")]
#[test]
fn shared_literal_facts_preserve_thresholds_and_positioned_evidence() {
    let build = |direct| {
        let mut builder = Matcher::builder();
        if direct {
            builder = builder.with_direct_evidence();
        }
        for id in 0..64 {
            let process = if id % 3 == 0 { Pt::DELETE } else { Pt::NONE };
            let rule = match id % 4 {
                0 => "token",
                1 => "token&token&other",
                2 => "other~token~token~token",
                _ => "token|other&token|other",
            };
            builder = builder.rule(process, id, rule);
        }
        builder.build().unwrap()
    };
    let shared = build(false);
    let direct = build(true);
    for text in [
        "token",
        "token token",
        "token token other",
        "token token token other",
        "other".repeat(30).as_str(),
        "to-ken to-ken other",
        "token ".repeat(500).as_str(),
    ] {
        assert_eq!(shared.is_match(text), direct.is_match(text));
        let sorted = |matcher: &Matcher| {
            let mut ids: Vec<_> = matcher
                .process(text)
                .into_iter()
                .map(|rule| rule.id)
                .collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(sorted(&shared), sorted(&direct), "{text:?}");
        assert_eq!(shared.find_first_match(text), direct.find_first_match(text));
    }
}

#[cfg(feature = "_bench")]
#[test]
fn shared_index_routes_hits_only_to_eligible_views() {
    use matcher_rs::SearchBackend::*;

    for backend in [Auto, Nfa, Dfa, ByteDaac, CharDaac] {
        let build = |layout, complex| {
            let builder = Matcher::builder().with_search_backend(backend);
            let mut builder = match layout {
                "shared" => builder.with_shared_index(),
                "interned" => builder.with_interned_indexes(),
                _ => builder,
            };
            builder = builder
                .rule(Pt::NONE, 1, "zhong")
                .rule(Pt::ROMANIZE, 2, "lang");
            if complex {
                builder = builder.rule(Pt::DELETE, 3, r"\bword\b&ord").rule(
                    Pt::NORMALIZE,
                    4,
                    "ss~spoiled",
                );
            }
            builder.build().unwrap()
        };

        for complex in [false, true] {
            let shared = build("shared", complex);
            let interned = build("interned", complex);
            let partitioned = build("local", complex);
            assert!(!shared.is_match("中"));
            assert_eq!(shared.find_first_match("中"), None);
            for text in [
                "",
                "中",
                "lang",
                "a zhong",
                "w-ord",
                "ß",
                "ß SPOILED",
                "中 w-ord ß",
            ] {
                let results = |matcher: &Matcher| {
                    let mut hits = matcher
                        .process(text)
                        .into_iter()
                        .map(|hit| (hit.process_type.bits(), hit.id))
                        .collect::<Vec<_>>();
                    hits.sort_unstable();
                    hits
                };
                for candidate in [&shared, &interned] {
                    assert_eq!(results(candidate), results(&partitioned), "{text:?}");
                    assert_eq!(
                        candidate.is_match(text),
                        partitioned.is_match(text),
                        "{text:?}"
                    );
                    assert_eq!(
                        candidate.find_first_match(text),
                        partitioned.find_first_match(text),
                        "{text:?}"
                    );
                }
            }
        }
    }
}

#[cfg(feature = "_bench")]
#[test]
fn identical_indexes_reuse_storage_and_keep_transformed_literal_probes() {
    let build = |intern| {
        let builder = Matcher::builder();
        let builder = if intern {
            builder.with_interned_indexes()
        } else {
            builder
        };
        builder
            .rule(Pt::NONE, 1, "zhong|needle")
            .rule(Pt::ROMANIZE, 2, "zhong|needle")
            .rule(Pt::EMOJI_NORM, 3, "zhong|needle")
            .build()
            .unwrap()
    };
    assert!(build(true).index_heap_bytes() < build(false).index_heap_bytes());
    let matcher = Matcher::builder()
        .with_interned_indexes()
        .rule(Pt::NONE, 1, "zhong")
        .rule(Pt::ROMANIZE, 2, "zhong")
        .build()
        .unwrap();
    assert!(matcher.is_match(&("中".to_owned() + &"無關輸入".repeat(512))));
    assert!(matcher.is_match(&("無關輸入".repeat(512) + "中")));
    assert!(!matcher.is_match(&"無關輸入".repeat(512)));
}

#[cfg(feature = "_bench")]
#[test]
fn one_literal_can_prove_a_group_without_discarding_other_views_or_vetoes() {
    let check = |builder: matcher_rs::MatcherBuilder| {
        let single = builder
            .rule(Pt::DELETE, 1, "ab")
            .rule(Pt::DELETE, 2, "ab")
            .rule(Pt::NORMALIZE, 3, "known~spoiled")
            .rule(Pt::NORMALIZE, 4, r"\bknown\b&known")
            .rule(Pt::ROMANIZE, 5, "zhong")
            .build()
            .unwrap();
        for (text, expected) in [
            ("", vec![]),
            ("a-b ab", vec![1, 2]),
            ("中", vec![5]),
            ("UNKNOWN", vec![3]),
            ("Known SPOILED", vec![4]),
            ("a-b 中 Known", vec![1, 2, 3, 4, 5]),
        ] {
            let mut actual = single
                .process(text)
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>();
            actual.sort_unstable();
            assert_eq!(actual, expected, "{text:?}");
            assert_eq!(single.is_match(text), !expected.is_empty(), "{text:?}");
            if let Some(hit) = single.find_match(text) {
                assert!(expected.contains(&hit.id), "{text:?}");
            } else {
                assert!(expected.is_empty(), "{text:?}");
            }
            assert_eq!(
                single.find_first_match(text).is_some(),
                !expected.is_empty(),
                "{text:?}"
            );
        }
    };
    check(Matcher::builder().with_literal_proofs());
    check(Matcher::builder().with_adaptive_literal_proofs());
    check(Matcher::builder().with_literal_proofs().with_shared_index());

    let raw = Matcher::builder()
        .with_literal_proofs()
        .rule(Pt::NONE, 2, "needle")
        .rule(Pt::NONE, 1, "needle")
        .build()
        .unwrap();
    let hit = raw.find_first_match("中 needle needle").unwrap();
    assert_eq!((hit.rule.id, hit.range), (1, 4..10));
    assert!(raw.find_first_match("中").is_none());
    let mut result = raw.process("needle");
    raw.process_into("needle needle", &mut result);
    raw.process_into("nothing", &mut result);
    assert_eq!(
        result.iter().map(|item| item.id).collect::<Vec<_>>(),
        [1, 2, 1, 2]
    );
}

#[cfg(feature = "_bench")]
#[test]
fn adaptive_literal_proof_agrees_with_fixed_plan_on_both_sides_of_length_cutoff() {
    for (process, needle, input) in [
        (Pt::NONE, "needle", "needle"),
        (Pt::DELETE, "ab", "a-b"),
        (Pt::ROMANIZE, "zhong", "中"),
    ] {
        let build =
            |builder: matcher_rs::MatcherBuilder| builder.rule(process, 9, needle).build().unwrap();
        let fixed = build(Matcher::builder());
        let adaptive = build(Matcher::builder().with_adaptive_literal_proofs());
        for length in [0usize, 63, 64, 65, 511] {
            let suffix = " ".repeat(length.saturating_sub(input.len()));
            for text in [
                suffix.clone(),
                format!("{input}{suffix}"),
                format!("{suffix}{input}"),
            ] {
                assert_eq!(adaptive.is_match(&text), fixed.is_match(&text));
                assert_eq!(adaptive.find_match(&text), fixed.find_match(&text));
                assert_eq!(adaptive.process(&text), fixed.process(&text));
                assert_eq!(
                    adaptive.find_first_match(&text),
                    fixed.find_first_match(&text)
                );
            }
        }
    }
}

#[cfg(feature = "_bench")]
#[test]
fn sparse_and_dense_queries_agree_across_views_and_workspace_switches() {
    let build = |builder| {
        let mut builder: matcher_rs::MatcherBuilder = builder;
        for id in 0..35_000 {
            builder = builder.rule(Pt::NONE, id, format!("unrelated-{id:05}!"));
        }
        builder
            .rule(Pt::DELETE, 40_000, "ab~a-b")
            .rule(Pt::DELETE, 40_001, "aa&aa")
            .rule(Pt::NORMALIZE, 40_002, r"\bcat\b&food~spoiled~spoiled")
            .rule(Pt::ROMANIZE, 40_003, "zhong&guo")
            .build()
            .unwrap()
    };
    let dense = build(Matcher::builder());
    let sparse = build(Matcher::builder().with_sparse_state());
    let adaptive = build(Matcher::builder().with_adaptive_state());
    let large = "filler ".repeat(2_700) + " 中 a-aa CAT food spoiled spoiled";
    for text in [
        "中 国 a-aa CAT food spoiled",
        &large,
        "a-b CAT food spoiled spoiled",
        "",
        "unrelated-34999! 中 国",
        "no match",
    ] {
        let collect = |matcher: &Matcher| {
            let mut matches = matcher
                .process(text)
                .into_iter()
                .map(|rule| (rule.process_type.bits(), rule.id))
                .collect::<Vec<_>>();
            matches.sort_unstable();
            matches
        };
        let expected = collect(&dense);
        for candidate in [&sparse, &adaptive] {
            assert_eq!(collect(candidate), expected);
            assert_eq!(candidate.is_match(text), !expected.is_empty());
            if let Some(hit) = candidate.find_match(text) {
                assert!(expected.contains(&(hit.process_type.bits(), hit.id)));
            } else {
                assert!(expected.is_empty());
            }
            assert_eq!(
                candidate.find_first_match(text),
                dense.find_first_match(text)
            );
        }
    }
}

#[cfg(feature = "_bench")]
#[test]
fn production_default_matches_fixed_plan_on_eligible_and_mixed_dictionaries() {
    let build = |builder: matcher_rs::MatcherBuilder, mixed: bool| {
        let builder = builder
            .rule(Pt::NONE, 3, "needle")
            .rule(Pt::DELETE, 4, "ab")
            .rule(Pt::ROMANIZE, 5, "zhong")
            .rule(Pt::NORMALIZE, 7, "needle");
        let builder = if mixed {
            builder.rule(Pt::NONE, 6, r"\bcat\b")
        } else {
            builder
        };
        builder.build().unwrap()
    };
    let long = "x".repeat(96);
    let late_delete = format!("{}a-b", "x".repeat(70));
    let delete_with_required_byte = format!("{}b", "x".repeat(70));
    for mixed in [false, true] {
        let fixed = build(Matcher::builder().with_fixed_plan(), mixed);
        let production = build(Matcher::builder(), mixed);
        for text in [
            "needle",
            "NEEDLE",
            "unchanged ASCII text",
            "a-b",
            "中",
            &long,
            &late_delete,
            &delete_with_required_byte,
            "cat",
            "concatenate",
            "nothing here",
        ] {
            assert_eq!(production.is_match(text), fixed.is_match(text), "{text:?}");
            assert_eq!(
                production.find_match(text),
                fixed.find_match(text),
                "{text:?}"
            );
            assert_eq!(production.process(text), fixed.process(text), "{text:?}");
            assert_eq!(
                production.find_first_match(text),
                fixed.find_first_match(text),
                "{text:?}"
            );
        }
    }
}

#[test]
#[cfg(feature = "_bench")]
fn single_normalize_literal_matches_fixed_plan() {
    let build = |builder: matcher_rs::MatcherBuilder| {
        builder.rule(Pt::NORMALIZE, 7, "needle").build().unwrap()
    };
    let fixed = build(Matcher::builder().with_fixed_plan());
    let production = build(Matcher::builder());
    let long_ascii_miss = format!("{}nothing here", "x".repeat(256));
    for text in [
        "needle",
        "NEEDLE",
        "Needle elsewhere",
        "unrelated 中文",
        long_ascii_miss.as_str(),
    ] {
        assert_eq!(production.is_match(text), fixed.is_match(text), "{text:?}");
        assert_eq!(
            production.find_match(text),
            fixed.find_match(text),
            "{text:?}"
        );
        assert_eq!(
            production.find_first_match(text),
            fixed.find_first_match(text),
            "{text:?}"
        );
    }
}

#[cfg(feature = "_bench")]
#[test]
fn literal_query_plans_preserve_results_and_original_proofs_across_qualified_views() {
    fn build(mut builder: matcher_rs::MatcherBuilder) -> Matcher {
        for key in 0..12 {
            for subscriber in 0..10 {
                builder = builder.rule(
                    Pt::NONE,
                    100 + key * 10 + subscriber,
                    format!("word-{key:02}!"),
                );
            }
        }
        builder
            .rule(Pt::NONE, 1, "abc|bc")
            .rule(Pt::DELETE, 1, "ab|a-b")
            .rule(Pt::NORMALIZE, 3, "ff|ss")
            .rule(Pt::ROMANIZE | Pt::EMOJI_NORM, 2, "zhong|grinning_face")
            .build()
            .unwrap()
    }

    let reference = build(Matcher::builder().with_fixed_plan());
    let literal = build(Matcher::builder().with_compiled_literal_queries());
    let shared = build(
        Matcher::builder()
            .with_shared_index()
            .with_compiled_literal_queries(),
    );
    let combined = build(
        Matcher::builder()
            .with_adaptive_state()
            .with_adaptive_literal_proofs()
            .with_compiled_literal_queries(),
    );
    let dense = (0..12)
        .map(|key| format!(" word-{key:02}!"))
        .collect::<String>()
        .repeat(3);
    for text in [
        "",
        "no hit",
        "abc a-b",
        "😀中ß",
        "中¼ﬀ",
        &dense,
        " word-02! word-02! word-11!",
        "😀 word-01! a-b abc 中",
    ] {
        let sorted = |matcher: &Matcher| {
            let mut matches = matcher
                .process(text)
                .into_iter()
                .map(|hit| (hit.process_type.bits(), hit.id, hit.expression.to_owned()))
                .collect::<Vec<_>>();
            matches.sort_unstable();
            matches
        };

        let expected = sorted(&reference);
        for candidate in [&literal, &shared, &combined] {
            assert_eq!(sorted(candidate), expected, "{text:?}");
            assert_eq!(
                candidate.is_match(text),
                reference.is_match(text),
                "{text:?}"
            );
            assert_eq!(
                candidate.find_first_match(text),
                reference.find_first_match(text),
                "{text:?}"
            );
            if let Some(hit) = candidate.find_match(text) {
                assert!(expected.contains(&(
                    hit.process_type.bits(),
                    hit.id,
                    hit.expression.to_owned()
                )));
            } else {
                assert!(expected.is_empty());
            }
            let mut reused = candidate.process("abc");
            let sentinel = reused.clone();
            candidate.process_into(text, &mut reused);
            assert_eq!(&reused[..sentinel.len()], &sentinel);
            assert_eq!(reused.len(), sentinel.len() + expected.len());
        }
    }
}

#[cfg(feature = "_bench")]
#[test]
fn direct_literal_plans_fall_back_for_guards_repeats_and_vetoes() {
    let build = |builder: matcher_rs::MatcherBuilder| {
        builder
            .rule(Pt::NONE, 1, "needle")
            .rule(Pt::DELETE, 2, r"\bab\b&ab~a-b")
            .rule(Pt::NORMALIZE, 3, "cat&cat")
            .build()
            .unwrap()
    };
    let fixed = build(Matcher::builder().with_fixed_plan());
    let candidate = build(Matcher::builder().with_compiled_literal_queries());
    for input in [
        "needle", "cat", "cat CAT", " ab a-b ", " ab aB ", "abcabin", "",
    ] {
        assert_eq!(candidate.process(input), fixed.process(input));
        assert_eq!(
            candidate.find_first_match(input),
            fixed.find_first_match(input)
        );
    }
}

#[cfg(feature = "_bench")]
#[test]
fn position_prefix_preserves_transformed_ranges_and_delete_ties() {
    let romanize =
        |builder: matcher_rs::MatcherBuilder| builder.rule(Pt::ROMANIZE, 7, "ong").build().unwrap();
    let fixed = romanize(
        Matcher::builder()
            .with_adaptive_literal_proofs()
            .with_compiled_literal_queries(),
    );
    let candidate = romanize(Matcher::builder().with_position_prefix());
    let texts = [
        format!("中{}", "無關輸入".repeat(30)),
        "無關輸入".repeat(40),
        format!("{}中{}", "x".repeat(63), "無關輸入".repeat(30)),
    ];
    for text in &texts {
        assert_eq!(
            candidate.find_first_match(text),
            fixed.find_first_match(text)
        );
        assert_eq!(candidate.process(text), fixed.process(text));
    }
    let expansion = candidate.find_first_match(&texts[0]).unwrap();
    assert_eq!((expansion.rule.id, expansion.range), (7, 0..3));
    assert!(candidate.find_first_match(&texts[1]).is_none());
    let late = candidate.find_first_match(&texts[2]).unwrap();
    assert_eq!((late.rule.id, late.range), (7, 63..66));

    let delete = |builder: matcher_rs::MatcherBuilder| {
        builder
            .rule(Pt::DELETE, 9, "ab")
            .rule(Pt::NONE, 10, "a-b")
            .build()
            .unwrap()
    };
    let delete_fixed = delete(
        Matcher::builder()
            .with_adaptive_literal_proofs()
            .with_compiled_literal_queries(),
    );
    let delete_candidate = delete(Matcher::builder().with_position_prefix());
    let delete_resume = delete(Matcher::builder().with_position_resume());
    let deleted_text = format!("a-b{}", "x".repeat(80));
    assert_eq!(
        delete_candidate.find_first_match(&deleted_text),
        delete_fixed.find_first_match(&deleted_text)
    );
    let deleted = delete_candidate.find_first_match(&deleted_text).unwrap();
    assert_eq!((deleted.rule.id, deleted.range.clone()), (10, 0..3));
    assert_eq!(delete_resume.find_first_match(&deleted_text), Some(deleted));
}

#[cfg(feature = "_bench")]
#[test]
fn position_resume_matches_full_projection_across_join_and_omitted_input() {
    let baseline = |pipeline, needle| {
        Matcher::builder()
            .with_adaptive_literal_proofs()
            .with_compiled_literal_queries()
            .rule(pipeline, 7, needle)
            .build()
            .unwrap()
    };
    let candidate = |pipeline, needle| {
        Matcher::builder()
            .with_position_resume()
            .rule(pipeline, 7, needle)
            .build()
            .unwrap()
    };

    let romanize = baseline(Pt::ROMANIZE, "ong");
    let romanize_resume = candidate(Pt::ROMANIZE, "ong");
    let cases = [
        (format!("中{}", "x".repeat(90)), Some(0..3)),
        (
            format!("{}中{}", "x".repeat(63), "x".repeat(90)),
            Some(63..66),
        ),
        ("x".repeat(200), None),
        (format!("無關{}", "x".repeat(90)), None),
    ];
    for (text, expected) in cases {
        let fixed = romanize.find_first_match(&text);
        let resumed = romanize_resume.find_first_match(&text);
        assert_eq!(resumed, fixed, "{text:?}");
        assert_eq!(resumed.map(|hit| hit.range), expected, "{text:?}");
    }

    let delete = baseline(Pt::DELETE, "ab");
    let delete_resume = candidate(Pt::DELETE, "ab");
    let deleted = format!("{}a-b{}", "x".repeat(62), "!".repeat(90));
    let fixed = delete.find_first_match(&deleted).unwrap();
    let resumed = delete_resume.find_first_match(&deleted).unwrap();
    assert_eq!(resumed, fixed);
    assert_eq!(resumed.range, 62..65);

    let absent = format!("{}-", "x-".repeat(80));
    assert_eq!(
        delete_resume.find_first_match(&absent),
        delete.find_first_match(&absent)
    );
    assert!(delete_resume.find_first_match(&absent).is_none());
}
