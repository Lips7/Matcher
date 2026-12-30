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
