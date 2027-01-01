use super::{
    Compiled, EvaluationPlan, ExistencePlan, GeneralRules, InputPlan, PackedRules, RuleSpec,
};
use crate::views::Transform;

// Inspect the actual plan chosen for a fixture, including packed fallbacks.
impl Compiled {
    pub(crate) fn plain_rules(&self) -> Option<&PackedRules> {
        match self {
            Self::Packed(p) => Some(p),
            Self::General(_) => None,
        }
    }
}

impl crate::Matcher {
    pub(crate) fn general(&self) -> &GeneralRules {
        let Compiled::General(g) = &*self.compiled else {
            panic!("expected a general dictionary");
        };
        g
    }

    pub(crate) fn general_mut(&mut self) -> &mut GeneralRules {
        let Compiled::General(g) = std::sync::Arc::get_mut(&mut self.compiled).unwrap() else {
            panic!("expected a general dictionary");
        };
        g
    }
}

impl GeneralRules {
    pub(crate) fn fixture(specs: Vec<RuleSpec<'_>>) -> Self {
        let Compiled::General(g) = Compiled::build(specs).unwrap() else {
            panic!("expected a general dictionary");
        };
        g
    }
}

#[test]
fn evaluation_plan_selection() {
    let build = |rules: &[(Transform, &str)]| {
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
    };
    let raw = Transform::NONE;
    assert!(matches!(
        build(&[(raw, "alpha"), (raw, "beta")]),
        Compiled::Packed(_)
    ));
    let plan = |rules: &[(Transform, &str)]| {
        let Compiled::General(g) = build(rules) else {
            panic!("expected general dictionary")
        };
        g.evaluation_plan
    };
    assert_eq!(plan(&[(raw, r"\balpha\b")]), EvaluationPlan::Direct);
    assert_eq!(plan(&[(raw, "alpha&beta")]), EvaluationPlan::Direct);
    assert_eq!(
        plan(&[(raw, "alpha~beta")]),
        EvaluationPlan::SingleVeto("beta".into())
    );
    for rule in ["alpha&beta{0,1}", r"alpha~\bbeta"] {
        assert_eq!(plan(&[(raw, rule)]), EvaluationPlan::General);
    }
    for rule in ["alpha~beta|gamma", "alpha~beta~gamma"] {
        let matcher = crate::Matcher::builder()
            .add_expression(1, raw, rule)
            .build()
            .unwrap();
        assert!(matcher.general().groups[0].local_masks().is_some());
    }
    assert_eq!(
        plan(&[(raw, "alpha&beta"), (Transform::NORMALIZE, "gamma&delta")]),
        EvaluationPlan::General
    );
}

fn existence_plan(transform: Transform, expression: &str) -> ExistencePlan {
    GeneralRules::fixture(vec![RuleSpec {
        kind: crate::RuleKind::Expression,
        transform,
        id: 1,
        text: expression.into(),
    }])
    .existence_plan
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
    let compiled = GeneralRules::fixture(vec![RuleSpec {
        kind: crate::RuleKind::Expression,
        transform: Transform::NORMALIZE,
        id: 1,
        text: "needle".into(),
    }]);
    assert!(compiled.literal_queries());
    assert!(compiled.groups[0].single_literal_proof());
    assert!(compiled.groups[0].targets.is_empty());
}

#[test]
fn identity_group_preserves_original_view_proofs() {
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
    let compiled = matcher.general();
    assert!(matches!(compiled.input, InputPlan::Identity(_)));
    assert_eq!(compiled.input_groups("中国", None, false).len(), 1);
    for input in ["a-lpha", "ＡＬＰＨＡ", &"x".repeat(65), &"中".repeat(22)] {
        let groups = compiled.input_groups(input, None, false);
        assert_eq!(groups.len(), 4);
        assert!(groups.iter().all(|g| !g.pipeline.contains(P::VARIANT)));
    }
    // Supplementary scalars only force a split for relevant mappings.
    assert_eq!(compiled.input_groups("𠀀alpha", None, false).len(), 1);
    for changed in ["⾒", "𠁔", "𐐀"] {
        assert_eq!(
            compiled.input_groups(changed, None, false).len(),
            compiled.groups.len()
        );
    }
    for text in ["中国", "ＡＬＰＨＡ", "a-lpha", "𠀀", "𠁔", "𐐀"] {
        let mask = compiled.shared_prefixes.source_mask(text).unwrap();
        assert!(std::ptr::eq(
            compiled.input_groups(text, Some(mask), false),
            compiled.input_groups(text, None, false),
        ));
        let groups = |mask| {
            compiled
                .query_groups(text, mask, false)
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
        "𠀀alpha",
        "𠁔中国",
        "ß",
    ];
    let expected = inputs.map(|t| snapshot(&matcher, t));
    matcher.general_mut().input = super::InputPlan::Separate;
    assert_eq!(expected, inputs.map(|t| snapshot(&matcher, t)));
}

#[test]
fn identity_group_preserves_thresholds_guards_and_vetoes() {
    use Transform as P;
    let mut matcher = crate::Matcher::builder()
        .add_expression(1, P::NONE, r"\bfoo\b&bar~stop")
        .add_expression(4, P::NORMALIZE, "aba{2,}~bad")
        .add_expression(2, P::DELETE, "a-b&ab~cancel")
        .add_expression(3, P::DELETE, "中|字&文~错")
        .build()
        .unwrap();
    assert!(matches!(matcher.general().input, InputPlan::Identity(_)));
    assert_eq!(
        matcher.general().input_groups("ababa", None, false).len(),
        1
    );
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
    matcher.general_mut().input = super::InputPlan::Separate;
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
        assert!(!matches!(matcher.general().input, InputPlan::Identity(_)));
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

#[test]
fn shared_nominations_preserve_links_before_a_unique_suffix() {
    let mut builder = crate::Matcher::builder();
    for id in 0..100 {
        let term = match id {
            0 | 2 | 5 => "common".to_owned(),
            1 | 4 => "second".to_owned(),
            _ => format!("tag{id:02}"),
        };
        builder = builder.add_expression(id, Transform::NONE, format!("{term}{{2,}}"));
    }
    let matcher = builder.build().unwrap();
    let text = "tag03 common second tag99 ".repeat(2);
    let expected = [0, 1, 2, 3, 4, 5, 99];
    let mut ids = matcher.match_ids(&text);
    ids.sort_unstable();
    assert_eq!(ids, expected);
    let mut hits: Vec<_> = matcher
        .find_all(&text)
        .into_iter()
        .map(|hit| hit.id)
        .collect();
    hits.sort_unstable();
    assert_eq!(hits, expected);
}
