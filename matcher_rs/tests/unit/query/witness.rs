use super::{Compiled, ExistencePlan, Transform};
use crate::compiler::RuleSpec;

#[test]
fn shared_literal_plan_requires_one_common_first_stage() {
    use Transform as P;
    let build = |pipelines: &[P]| {
        Compiled::build(
            pipelines
                .iter()
                .enumerate()
                .flat_map(|(index, &transform)| {
                    ["alpha", "臺灣", "beta"].into_iter().enumerate().map(
                        move |(word, expression)| RuleSpec {
                            kind: crate::RuleKind::Expression,
                            transform,
                            id: (index * 3 + word) as u32,
                            text: expression.into(),
                        },
                    )
                })
                .collect(),
        )
        .unwrap()
    };
    let shared = build(&[
        P::NORMALIZE | P::VARIANT,
        P::NORMALIZE | P::ROMANIZE_COMPACT,
    ]);
    assert!(matches!(shared.existence_plan, ExistencePlan::SharedViews));
    for text in [
        "",
        "nothing",
        "ALPHA",
        "臺灣",
        "台湾",
        "beta",
        "🙂ＡＬＰＨＡ臺灣",
        "a-b",
        "ﬃ",
    ] {
        for text in [text.to_owned(), format!("{}{text}", "x".repeat(4096))] {
            let expected = shared.any_literal_group::<false>(&text);
            assert_eq!(
                shared.any_literal_group::<true>(&text),
                expected,
                "{text:?}"
            );
            assert_eq!(shared.literal_exists(&text), Some(expected.is_some()));
            assert_eq!(
                shared.any_literal(&text),
                expected.map(|id| shared.general_rules()[id].id())
            );
        }
    }
    for pipelines in [
        &[P::NORMALIZE, P::ROMANIZE][..],
        &[P::NONE, P::NORMALIZE],
        &[P::NORMALIZE],
    ] {
        assert!(!matches!(
            build(pipelines).existence_plan,
            ExistencePlan::SharedViews
        ));
    }
}

#[test]
fn literal_prefix_miss_keeps_crossing_matches() {
    let compiled = Compiled::build(
        ["alpha", "beta"]
            .into_iter()
            .enumerate()
            .map(|(id, word)| RuleSpec {
                kind: crate::RuleKind::Expression,
                transform: Transform::NORMALIZE,
                id: id as u32,
                text: word.into(),
            })
            .collect(),
    )
    .unwrap();
    for (offset, early) in [(0, true), (62, false), (128, false)] {
        let text = format!("{}ALPHA{}", "x".repeat(offset), "x".repeat(4096));
        assert_eq!(
            compiled.groups[0].early_literal_rule(&text).is_some(),
            early
        );
        assert_eq!(compiled.literal_exists(&text), Some(true));
        assert!(compiled.any_literal(&text).is_some());
    }
}

#[test]
fn normalized_witness_keeps_the_requested_pipeline() {
    let build = |transform, words: &[&str]| {
        Compiled::build(
            words
                .iter()
                .enumerate()
                .map(|(id, word)| RuleSpec {
                    kind: crate::RuleKind::Literal,
                    transform,
                    id: id as u32,
                    text: (*word).into(),
                })
                .collect(),
        )
        .unwrap()
    };
    let check = |compiled: &Compiled, text: &str, expected: Option<u32>| {
        assert_eq!(
            compiled.literal_exists(text),
            Some(expected.is_some()),
            "{text}"
        );
        assert_eq!(compiled.any_literal(text), expected, "{text}");
    };
    let compact = build(
        Transform::DELETE | Transform::NORMALIZE,
        &["ab", "cd", "猫犬"],
    );
    check(&compact, "a b", Some(0));
    check(&compact, "猫 犬", Some(2));
    check(&compact, "Ｃ D", Some(1));
    let normalized = build(Transform::NORMALIZE, &["見学", "会社", "σ猫", "猫a", "аб"]);
    for (text, expected) in [
        ("見学", Some(0)),
        ("⾒学", Some(0)),
        ("㍿", Some(1)),
        ("Σ猫", Some(2)),
        ("猫Ａ", Some(3)),
        ("АБ", Some(4)),
        ("а б", None),
        ("🦀", None),
        ("⾒", None),
    ] {
        check(&normalized, text, expected);
    }
}

#[test]
fn normalized_witness_shares_scalar_transitions_without_changing_raw_labels() {
    let words = ["σ猫".to_owned(), "会社".to_owned()]
        .into_iter()
        .chain((0..256).map(|i| char::from_u32(0x5000 + i).unwrap().to_string()));
    let compiled = Compiled::build(
        words
            .enumerate()
            .map(|(id, word)| RuleSpec {
                kind: crate::RuleKind::Literal,
                transform: Transform::NORMALIZE,
                id: id as u32,
                text: word.into(),
            })
            .collect(),
    )
    .unwrap();
    let group = &compiled.groups[0];
    assert!(matches!(
        group.normalized.as_deref(),
        Some(crate::search::Normalized::Stable(_))
    ));
    assert!(group.index.first_pattern("Σ猫").is_none());
    assert_eq!(group.normalized_answer("Σ猫"), Some(Some(0)));
    assert_eq!(group.normalized_answer("Σ犬"), Some(None));
    assert_eq!(group.normalized_answer("㍿"), None);
    assert_eq!(compiled.any_literal("㍿"), Some(1));
}

#[test]
fn short_answers_resolve_source_ties_and_shared_subscribers() {
    let p = Transform::NORMALIZE;
    let mut builder = crate::Matcher::builder()
        .add_expression(u32::MAX, p, "f|bank")
        .add_expression(42, p, "ffi|bank")
        .add_expression(7, p, "fi|ank")
        .add_expression(9, p, "猫|cat");
    for id in 100..140 {
        builder = builder.add_expression(id, p, format!("word{id}|term{id}"));
    }
    let matcher = builder.build().unwrap();
    assert!(matcher.compiled.aligned_literal_plan());
    for prefix in [64, 383, 512, 2048, 4096] {
        let text = format!("{}ﬃ", ".".repeat(prefix));
        let hit = matcher.find(&text).unwrap();
        assert_eq!((hit.id, hit.start, hit.end), (7, prefix, prefix + 3));
        assert!(matcher.is_match(&text));
        assert!(matches!(matcher.find_any(&text), Some(7 | 42 | u32::MAX)));
    }
    for (text, expected) in [
        ("abc", None),
        ("xBANK", Some((42, 1, 5))),
        ("xＢＡＮＫ", Some((42, 1, 13))),
        ("xﬃ", Some((7, 1, 4))),
        ("xffi", Some((u32::MAX, 1, 2))),
        ("x猫ﬃ", Some((9, 1, 4))),
    ] {
        assert_eq!(
            matcher.find(text).map(|m| (m.id, m.start, m.end)),
            expected,
            "{text:?}"
        );
        assert_eq!(matcher.is_match(text), expected.is_some());
        let any = matcher.find_any(text);
        assert_eq!(any.is_some(), expected.is_some());
        if let Some(id) = any {
            assert!(matcher.match_ids(text).contains(&id));
        }
    }
}

#[test]
fn aligned_witness_keeps_words_crossing_a_late_projection() {
    let p = Transform::NORMALIZE;
    let matcher = crate::Matcher::builder()
        .add_expression(5, p, "猫株|猫雪花")
        .add_expression(9, p, "会社長|花見")
        .build()
        .unwrap();
    assert!(matcher.compiled.aligned_literal_plan());
    let group = &matcher.compiled.groups[0];
    for n in [0, 1, 22, 128, 1365, 1366, 10_000] {
        let pad = "山".repeat(n);
        for (middle, expected) in [
            ("猫㍿", Some(5)),
            ("㍿長", Some(9)),
            ("㍿", None),
            ("猫㍿見", Some(5)),
            ("花㍿見", None),
        ] {
            let text = format!("{pad}{middle}{pad}");
            let (index, offset) = group.normalized_literal_start(&text).unwrap();
            assert!(group.normalized_pattern(index, &text[offset..]).is_err());
            assert_eq!(matcher.find_any(&text), expected);
            assert_eq!(matcher.is_match(&text), expected.is_some());
        }
    }
}

#[test]
fn aligned_witness_retains_the_last_possible_start_before_an_edit() {
    let p = Transform::NORMALIZE;
    let matcher = crate::Matcher::builder()
        .add_expression(7, p, "abcf|雪")
        .add_expression(9, p, "牛|马")
        .build()
        .unwrap();
    let group = &matcher.compiled.groups[0];
    assert_eq!(group.index.max_pattern_len(), 4);
    for pad in ["山".to_owned(), "山".repeat(8192)] {
        let text = format!("{pad}abcﬃ");
        let index = group.normalized.as_deref().unwrap();
        assert_eq!(group.normalized_pattern(index, &text), Err(pad.len() + 3));
        assert_eq!(
            group
                .scalar_witness(index, &text)
                .map(|p| group.postings(p)[0].id),
            Some(7)
        );
        assert_eq!(matcher.find_any(&text), Some(7));
        assert!(!matcher.is_match(&format!("{pad}xbcﬃ")));
    }
}

#[test]
fn folded_witness_covers_every_start_and_shared_spelling() {
    let p = Transform::NORMALIZE;
    for width in [5, 96] {
        let long = "q".repeat(width);
        let matcher = crate::Matcher::builder()
            .add_expression(7, p, "card|payment")
            .add_expression(9, p, "card|office")
            .add_literal(11, p, "money")
            .add_literal(13, p, long)
            .build()
            .unwrap();
        assert!(matcher.compiled.aligned_literal_plan());
        let group = &matcher.compiled.groups[0];
        assert!(group.ascii_folded);
        assert!(group.index.unfiltered_dfa().is_some());
        assert_eq!(group.stream_index().is_some(), width > 63);

        // Check every vector start, then force a false candidate at zero
        // so the real hit crosses the serial probe and lane boundaries.
        for prefix in ["", "CarX"] {
            for pos in 0..=508 {
                let text = format!("{prefix}{}CaRd{}", ".".repeat(pos), ".".repeat(508 - pos));
                assert!(matcher.is_match(&text));
                assert!(matches!(matcher.find_any(&text), Some(7 | 9)));
            }
        }
        // A false candidate cannot discard an earlier normalization edit.
        for n in 0..=68 {
            let pad = ".".repeat(n);
            assert_eq!(matcher.find_any(&format!("猫{pad}CarX")), None);
            assert!(matches!(
                matcher.find_any(&format!("猫{pad}CarXCaRd")),
                Some(7 | 9)
            ));
            assert_eq!(matcher.find_any(&format!("ｏffice{pad}CarX")), Some(9));
        }
        let short = "Q".repeat(width - 1);
        assert_eq!(matcher.find_any(&short), None);
        assert_eq!(matcher.find_any(&format!("{short}Q")), Some(13));
        for (word, expected) in [
            ("oﬃce", Some(9)),
            ("PAＹMENT", Some(7)),
            ("mOnEy", Some(11)),
            ("pa🙂yment", None),
        ] {
            let text = format!("猫{}{word}犬", ".".repeat(127));
            assert_eq!(matcher.find_any(&text), expected);
            assert_eq!(matcher.is_match(&text), expected.is_some());
        }
    }
}

#[test]
fn aligned_witness_preserves_folded_prefix_crossings() {
    let longest = "quickbrownfoxjumpsoverthelazydogandkeepsrunningdowntheroad";
    let p = Transform::NORMALIZE;
    let matcher = crate::Matcher::builder()
        .add_expression(7, p, "alpha|beta")
        .add_expression(9, p, "gamma|delta|office")
        .add_literal(11, p, longest)
        .build()
        .unwrap();
    assert!(matcher.compiled.aligned_literal_plan());
    let group = &matcher.compiled.groups[0];
    assert!(group.ascii_folded);
    assert!(group.stream_index().is_some());
    for n in [0, 61, 128, 2048] {
        let pad = "x".repeat(n);
        for (word, id) in [
            ("AlPhＡ", Some(7)),
            ("𝕒lpha", Some(7)),
            ("ＡＬＰＨＡ", Some(7)),
            ("AlＰ🙂ha", None),
            ("oﬃce", Some(9)),
            ("oﬃx", None),
            ("ＢALPHA", Some(7)),
            ("β", None),
        ] {
            let text = format!("猫{pad}{word}犬");
            assert_eq!(matcher.find_any(&text), id);
            assert_eq!(matcher.is_match(&text), id.is_some());
        }
    }
    let crossing = format!("{}{}Ｄ", "x".repeat(64), &longest[..longest.len() - 1]);
    assert_eq!(matcher.find_any(&crossing), Some(11));
    let both = "Ａlpha GAMMA";
    assert!(matches!(matcher.find_any(both), Some(7 | 9)));
    assert_eq!(matcher.find(both).unwrap().id, 7);
    let tail = "x".repeat(8192);
    let mixed = format!("{}AlPhA{}", "x".repeat(60), "猫".repeat(4096));
    assert!(group.stream_dfa(&mixed, super::Goal::Ids).is_some());
    let pad = "x".repeat(65 - longest.len());
    for ending in ["D", "Ｄ"] {
        let text = format!(
            "{pad}{}{ending}{}",
            &longest[..longest.len() - 1],
            "猫".repeat(4096)
        );
        assert_eq!(matcher.find_any(&text), Some(11));
        assert!(matcher.is_match(&text));
    }
    assert!(matches!(group.document_witness(&mixed), Some(Some(_))));
    assert_eq!(matcher.find_any(&mixed), Some(7));
    for n in [0, 59, 60, 63, 64, 4096] {
        let pad = "x".repeat(n);
        for (word, id) in [
            ("AlPhA", Some(7)),
            ("GAMMA", Some(9)),
            ("AlPhＡ", Some(7)),
            ("alphaＡ", Some(7)),
            ("AlPhＢ", None),
            ("x", None),
        ] {
            let text = format!("{pad}{word}{tail}");
            assert_eq!(matcher.find_any(&text), id);
            assert_eq!(matcher.is_match(&text), id.is_some());
        }
    }
}

#[test]
fn aligned_witness_preserves_required_non_ascii_filter() {
    let mut builder = crate::Matcher::builder();
    for (id, word) in ["a猫", "b狗", "c牛", "d羊"].into_iter().enumerate() {
        builder = builder.add_literal(id as u32, Transform::NORMALIZE, word);
    }
    let matcher = builder.build().unwrap();
    let plan = &matcher.compiled;
    assert!(plan.aligned_literal_plan());
    assert!(plan.groups[0].ascii_folded);
    assert!(plan.ascii_literal_view().is_none());
    assert_eq!(matcher.find_any("Ａ猫"), Some(0));
    let text = "abcde".repeat(2048);
    assert!(plan.aligned_witness(&text, |_, _| ()).is_none());
    assert!(!matcher.is_match(&text));
    assert_eq!(matcher.find_any(&format!("{text}B狗")), Some(1));
}

#[test]
fn paired_witness_resolves_the_reporting_dictionary_across_the_probe() {
    let rules = [Transform::DELETE, Transform::NORMALIZE]
        .into_iter()
        .enumerate()
        .flat_map(|(lane, transform)| {
            (0..12).map(move |i| RuleSpec {
                kind: crate::RuleKind::Literal,
                transform,
                id: (lane * 100 + i) as u32,
                text: format!("marker{i:02}").into(),
            })
        });
    let compiled = Compiled::build(rules.collect()).unwrap();
    assert!(matches!(compiled.existence_plan, ExistencePlan::StreamPair));
    for (middle, expected) in [
        ("m-arker01".to_owned(), Some(1)),
        (format!("mar{}ker02", "-".repeat(128)), Some(2)),
        ("MARＫER03".to_owned(), Some(103)),
        ("MARKER04".to_owned(), Some(104)),
        ("unrelated".to_owned(), None),
    ] {
        for start in [0, 61] {
            let text = format!("{}{middle}猫{}", "x".repeat(start), "x".repeat(4096));
            assert_eq!(compiled.find_any(&text), expected);
            assert_eq!(compiled.is_match(&text), expected.is_some());
        }
    }
}
