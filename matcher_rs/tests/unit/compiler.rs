use super::{Compiled, EvaluationPlan, ExistencePlan, InputPlan, RuleSpec};
use crate::views::Transform;

#[test]
fn evaluation_plan_selection() {
    let plan = |rules: &[(Transform, &str)]| {
        Compiled::build(
            rules
                .iter()
                .enumerate()
                .map(|(id, &(transform, expression))| RuleSpec {
                    kind: crate::RuleKind::Expression,
                    transform,
                    id: id as u32,
                    text: expression.into(),
                })
                .collect(),
        )
        .unwrap()
        .evaluation_plan
    };
    let raw = Transform::NONE;
    assert_eq!(
        plan(&[(raw, "alpha"), (raw, "beta")]),
        EvaluationPlan::Literals
    );
    assert_eq!(plan(&[(raw, r"\balpha\b")]), EvaluationPlan::Direct);
    assert_eq!(plan(&[(raw, "alpha&beta")]), EvaluationPlan::Direct);
    assert_eq!(
        plan(&[(raw, "alpha~beta")]),
        EvaluationPlan::SingleVeto("beta".into())
    );
    for rule in [
        "alpha&beta{0,1}",
        "alpha~beta|gamma",
        r"alpha~\bbeta",
        "alpha~beta~gamma",
    ] {
        assert_eq!(plan(&[(raw, rule)]), EvaluationPlan::General);
    }
    assert_eq!(
        plan(&[(raw, "alpha&beta"), (Transform::NORMALIZE, "gamma&delta")]),
        EvaluationPlan::General
    );
}

fn existence_plan(transform: Transform, expression: &str) -> ExistencePlan {
    Compiled::build(vec![RuleSpec {
        kind: crate::RuleKind::Expression,
        transform,
        id: 1,
        text: expression.into(),
    }])
    .unwrap()
    .existence_plan
}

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
fn original_literal_existence_route_is_narrowly_eligible() {
    assert!(matches!(
        existence_plan(Transform::NONE, "needle"),
        ExistencePlan::OriginalLiteral
    ));
    assert!(matches!(
        existence_plan(Transform::NORMALIZE, "needle"),
        ExistencePlan::Views
    ));
    assert!(matches!(
        existence_plan(Transform::VARIANT | Transform::ROMANIZE, "needle"),
        ExistencePlan::OriginalLiteral
    ));
    assert!(matches!(
        existence_plan(Transform::VARIANT | Transform::ROMANIZE, "zhong"),
        ExistencePlan::Views
    ));
    assert!(matches!(
        existence_plan(Transform::NONE, r"\bneedle\b"),
        ExistencePlan::General
    ));
    assert!(matches!(
        existence_plan(Transform::NONE, "needle&end"),
        ExistencePlan::General
    ));
}

#[test]
fn single_normalized_literal_uses_literal_queries() {
    let compiled = Compiled::build(vec![RuleSpec {
        kind: crate::RuleKind::Expression,
        transform: Transform::NORMALIZE,
        id: 1,
        text: "needle".into(),
    }])
    .unwrap();
    assert!(compiled.literal_queries());
    assert!(compiled.groups[0].single_literal_proof());
    assert!(compiled.groups[0].segments.is_empty());
}

#[test]
fn identity_group_preserves_original_view_proofs() {
    use std::sync::Arc;

    use Transform as P;

    use crate::Matcher;

    let mut matcher = Matcher::builder()
        .add_expression(1, P::NONE, "alpha")
        .add_expression(7, P::NORMALIZE, "ALPHA")
        .add_expression(8, P::DELETE, "alpha")
        .add_expression(2, P::DELETE, "a-b")
        .add_expression(3, P::NORMALIZE, "beta|alpha")
        .add_expression(4, P::NONE, "ab|ba")
        .add_expression(5, P::VARIANT | P::NORMALIZE, "臺灣|中国")
        .add_expression(6, P::DELETE | P::NORMALIZE, "alpha")
        .build()
        .unwrap();
    let compiled = &matcher.compiled;
    assert!(matches!(compiled.input, InputPlan::Identity(_)));
    assert_eq!(compiled.input_groups("中国", None).len(), 1);
    for changed in ["ＡＬＰＨＡ", "a-lpha", "𠀀", &"x".repeat(65)] {
        assert_eq!(
            compiled.input_groups(changed, None).len(),
            compiled.groups.len()
        );
    }
    for text in ["中国", "ＡＬＰＨＡ", "a-lpha", "𠀀"] {
        let mask = compiled.shared_prefixes.source_mask(text).unwrap();
        assert!(std::ptr::eq(
            compiled.input_groups(text, Some(mask)),
            compiled.input_groups(text, None),
        ));
        let groups = |mask| {
            compiled
                .query_groups_with_mask(text, mask)
                .map(|g| g.pipeline)
                .collect::<Vec<_>>()
        };
        assert_eq!(groups(Some(mask)), groups(None));
    }
    let snapshot = |m: &Matcher, text: &str| {
        let mut ids = Vec::new();
        for r in m.find_all(text).into_iter().map(|h| h.id) {
            ids.push((r, m.rule(r).unwrap().text.to_owned()));
        }
        ids.sort_unstable();
        let mut output = m
            .match_ids(text)
            .into_iter()
            .map(|r| (r, m.rule(r).unwrap().text.to_owned()))
            .collect::<Vec<_>>();
        output.sort_unstable();
        assert_eq!(ids, output);
        assert_eq!(m.is_match(text), !ids.is_empty());
        assert_eq!(m.find_any(text).is_some(), !ids.is_empty());
        let first = m
            .find(text)
            .map(|r| (r.start, r.end, r.id, m.rule(r.id).unwrap().text.to_owned()));
        (ids, first)
    };
    let inputs = [
        "",
        "alpha",
        "alphaalpha",
        "ababa",
        "a-b",
        "a-lpha",
        "中国",
        "臺灣",
        "ﬃ",
        "🙂ＡＬＰＨＡ",
        "ß",
    ];
    let expected = inputs.map(|t| snapshot(&matcher, t));
    Arc::get_mut(&mut matcher.compiled).unwrap().input = super::InputPlan::Separate;
    assert_eq!(expected, inputs.map(|t| snapshot(&matcher, t)));
}

#[test]
fn identity_group_preserves_thresholds_guards_and_vetoes() {
    use std::sync::Arc;

    use Transform as P;
    let mut matcher = crate::Matcher::builder()
        .add_expression(1, P::NONE, r"\bfoo\b&bar~stop")
        .add_expression(4, P::NORMALIZE, "aba{2,}~bad")
        .add_expression(2, P::DELETE, "a-b&ab~cancel")
        .add_expression(3, P::DELETE, "中|字&文~错")
        .build()
        .unwrap();
    assert!(matches!(matcher.compiled.input, InputPlan::Identity(_)));
    assert_eq!(matcher.compiled.input_groups("ababa", None).len(), 1);
    let snapshot = |m: &crate::Matcher, text: &str| {
        let mut words = m
            .match_ids(text)
            .into_iter()
            .map(|r| m.rule(r).unwrap().text.to_owned())
            .collect::<Vec<_>>();
        words.sort();
        let first = m
            .find(text)
            .map(|r| (r.start, r.end, m.rule(r.id).unwrap().text.to_owned()));
        (words, first, m.is_match(text))
    };
    let inputs = [
        "ababa",
        "ababaBAD",
        "中文",
        "错中文",
        "a-b",
        "a-bcancel",
        "foo bar",
        "foobar",
        "ababa stop",
    ];
    let expected = inputs.map(|s| snapshot(&matcher, s));
    Arc::get_mut(&mut matcher.compiled).unwrap().input = super::InputPlan::Separate;
    assert_eq!(expected, inputs.map(|s| snapshot(&matcher, s)));
}

#[test]
fn one_pipeline_does_not_build_an_identity_group() {
    use Transform as P;
    for transform in [P::NORMALIZE, P::DELETE, P::DELETE | P::NORMALIZE] {
        let matcher = crate::Matcher::builder()
            .add_expression(1, transform, "a-b&beta")
            .add_expression(2, transform, "beta")
            .build()
            .unwrap();
        assert!(!matches!(matcher.compiled.input, InputPlan::Identity(_)));
    }
}

#[test]
fn canonical_guard_and_threshold_merging() {
    let matcher = crate::Matcher::builder()
        .add_expression(
            7,
            Transform::NORMALIZE,
            r"\bA|a\b{3,}&a\b|\ba&\ba|a\b&B{0,1}&b{0,2}",
        )
        .build()
        .unwrap();
    for text in ["stale", "a a", "xax a a", "a a a b b"] {
        assert!(!matcher.is_match(text), "{text}");
    }
    assert!(matcher.is_match("xa a ax b"));
}
