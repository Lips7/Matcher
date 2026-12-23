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
