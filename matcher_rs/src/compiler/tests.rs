use super::{Compiled, EvaluationPlan, ExistencePlan, InputPlan, RuleSpec};
use crate::views::ProcessType;

#[test]
fn evaluation_plan_selection() {
    let plan = |rules: &[(ProcessType, &str)]| {
        Compiled::build(
            rules
                .iter()
                .enumerate()
                .map(|(id, &(process_type, expression))| RuleSpec {
                    process_type,
                    id: id as u32,
                    expression: expression.into(),
                })
                .collect(),
        )
        .unwrap()
        .evaluation_plan
    };
    let raw = ProcessType::NONE;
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
        "alpha~beta~beta",
        "alpha~beta|gamma",
        r"alpha~\bbeta",
        "alpha~beta~gamma",
    ] {
        assert_eq!(plan(&[(raw, rule)]), EvaluationPlan::General);
    }
    assert_eq!(
        plan(&[(raw, "alpha&beta"), (ProcessType::NORMALIZE, "gamma&delta")]),
        EvaluationPlan::General
    );
}

fn existence_plan(process_type: ProcessType, expression: &str) -> ExistencePlan {
    Compiled::build(vec![RuleSpec {
        process_type,
        id: 1,
        expression: expression.into(),
    }])
    .unwrap()
    .existence_plan
}

#[test]
fn shared_literal_plan_requires_one_common_first_stage() {
    use ProcessType as P;
    let build = |pipelines: &[P]| {
        Compiled::build(
            pipelines
                .iter()
                .enumerate()
                .flat_map(|(index, &process_type)| {
                    ["alpha", "臺灣", "beta"].into_iter().enumerate().map(
                        move |(word, expression)| RuleSpec {
                            process_type,
                            id: (index * 3 + word) as u32,
                            expression: expression.into(),
                        },
                    )
                })
                .collect(),
        )
        .unwrap()
    };
    let shared = build(&[
        P::VARIANT_NORM | P::NORMALIZE,
        P::VARIANT_NORM | P::ROMANIZE,
    ]);
    assert!(shared.shared_literal_views());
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
                shared.any_literal(&text).map(|hit| hit.word_id),
                expected.map(|id| shared.general_rules()[id].matching().word_id)
            );
        }
    }
    assert!(!build(&[P::NORMALIZE, P::ROMANIZE]).shared_literal_views());
    assert!(!build(&[P::NONE, P::NORMALIZE]).shared_literal_views());
    assert!(!build(&[P::NORMALIZE]).shared_literal_views());
}

#[test]
fn literal_prefix_miss_keeps_crossing_matches() {
    let compiled = Compiled::build(
        ["alpha", "beta"]
            .into_iter()
            .enumerate()
            .map(|(id, word)| RuleSpec {
                process_type: ProcessType::NORMALIZE,
                id: id as u32,
                expression: word.into(),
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
        existence_plan(ProcessType::NONE, "needle"),
        ExistencePlan::OriginalLiteral
    ));
    assert!(matches!(
        existence_plan(ProcessType::NORMALIZE, "needle"),
        ExistencePlan::Views
    ));
    assert!(matches!(
        existence_plan(ProcessType::VARIANT_NORM | ProcessType::ROMANIZE, "needle"),
        ExistencePlan::Views
    ));
    assert!(matches!(
        existence_plan(ProcessType::NONE, r"\bneedle\b"),
        ExistencePlan::General
    ));
    assert!(matches!(
        existence_plan(ProcessType::NONE, "needle&end"),
        ExistencePlan::General
    ));
}

#[test]
fn single_normalized_literal_uses_literal_queries() {
    let compiled = Compiled::build(vec![RuleSpec {
        process_type: ProcessType::NORMALIZE,
        id: 1,
        expression: "needle".into(),
    }])
    .unwrap();
    assert!(compiled.literal_queries());
    assert!(compiled.groups[0].single_literal_proof());
    assert!(compiled.groups[0].segments.is_empty());
}

#[test]
fn identity_group_preserves_original_view_proofs() {
    use std::sync::Arc;

    use ProcessType as P;

    use crate::SimpleMatcher;

    let mut matcher = SimpleMatcher::builder()
        .add_word(P::NONE, 1, "alpha")
        .add_word(P::NORMALIZE, 1, "ALPHA")
        .add_word(P::DELETE, 1, "alpha")
        .add_word(P::DELETE, 2, "a-b")
        .add_word(P::NORMALIZE, 3, "beta|alpha")
        .add_word(P::NONE, 4, "ab|ba")
        .add_word(P::VARIANT_NORM | P::NORMALIZE, 5, "臺灣|中国")
        .add_word(P::DELETE | P::NORMALIZE, 6, "alpha")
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
        let groups = |mask| {
            compiled
                .query_groups_with_mask(text, mask)
                .map(|g| g.pipeline)
                .collect::<Vec<_>>()
        };
        assert_eq!(groups(Some(mask)), groups(None));
    }
    let snapshot = |m: &SimpleMatcher, text: &str| {
        let mut ids = Vec::new();
        m.for_each_match(text, |r| {
            ids.push((r.word_id, r.word.into_owned()));
            false
        });
        ids.sort_unstable();
        let mut output = m
            .process(text)
            .into_iter()
            .map(|r| (r.word_id, r.word.into_owned()))
            .collect::<Vec<_>>();
        output.sort_unstable();
        assert_eq!(ids, output);
        assert_eq!(m.is_match(text), !ids.is_empty());
        assert_eq!(m.find_match(text).is_some(), !ids.is_empty());
        let first = m
            .find_first_match(text)
            .map(|r| (r.start, r.end, r.result.word_id, r.result.word.into_owned()));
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

    use ProcessType as P;
    let mut matcher = crate::SimpleMatcher::builder()
        .add_word(P::NONE, 1, r"\bfoo\b&bar~stop")
        .add_word(P::NORMALIZE, 1, "aba&aba~bad")
        .add_word(P::DELETE, 2, "a-b&ab~cancel")
        .add_word(P::DELETE, 3, "中|字&文~错")
        .build()
        .unwrap();
    assert!(matches!(matcher.compiled.input, InputPlan::Identity(_)));
    assert_eq!(matcher.compiled.input_groups("ababa", None).len(), 1);
    let snapshot = |m: &crate::SimpleMatcher, text: &str| {
        let mut words = m
            .process(text)
            .into_iter()
            .map(|r| r.word.into_owned())
            .collect::<Vec<_>>();
        words.sort();
        let first = m
            .find_first_match(text)
            .map(|r| (r.start, r.end, r.result.word.into_owned()));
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
    use ProcessType as P;
    for process in [P::NORMALIZE, P::DELETE, P::DELETE | P::NORMALIZE] {
        let matcher = crate::SimpleMatcher::builder()
            .add_word(process, 1, "a-b&beta")
            .add_word(process, 2, "beta")
            .build()
            .unwrap();
        assert!(!matches!(matcher.compiled.input, InputPlan::Identity(_)));
    }
}

#[test]
fn canonical_overwrites_precede_guard_and_threshold_merging() {
    let matcher = crate::SimpleMatcher::builder()
        .add_word(ProcessType::Normalize, 7, "stale")
        .add_word(ProcessType::Normalize | ProcessType::NONE, 7, "invalid|")
        .add_word(ProcessType::Normalize, 7, r"\bA|a\b&a\b|\ba&\ba|a\b~B~b")
        .build()
        .unwrap();
    for text in ["stale", "a a", "xax a a", "a a a b b"] {
        assert!(!matcher.is_match(text), "{text}");
    }
    assert!(matcher.is_match("xa a ax b"));
}
