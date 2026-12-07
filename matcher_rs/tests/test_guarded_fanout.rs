use matcher_rs::{Matcher, ProcessType};

fn matcher(builder: matcher_rs::MatcherBuilder) -> Matcher {
    builder
        .rule(ProcessType::NONE, 0, r"\bneedle")
        .rule(ProcessType::NONE, 1, r"needle\b")
        .rule(ProcessType::NONE, 2, r"\bneedle\b")
        .rule(ProcessType::NONE, 3, "needle")
        .rule(ProcessType::NONE, 4, r"\bneedle")
        .rule(ProcessType::NONE, 5, r"needle\b")
        .rule(ProcessType::NONE, 6, r"\bneedle\b")
        .rule(ProcessType::NONE, 7, "needle")
        .build()
        .unwrap()
}

#[test]
fn guarded_fanout_unions_boundary_classes_across_repeated_hits() {
    let candidate = matcher(Matcher::builder());
    let input = "needleX Xneedle needle";
    let ids = |matcher: &Matcher, input: &str| {
        let mut ids: Vec<_> = matcher
            .process(input)
            .into_iter()
            .map(|hit| hit.id)
            .collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids(&candidate, input), [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(ids(&candidate, "needleX Xneedle"), [0, 1, 3, 4, 5, 7]);

    #[cfg(feature = "_bench")]
    {
        let fixed = matcher(Matcher::builder().with_fixed_plan());
        assert_eq!(ids(&candidate, input), ids(&fixed, input));
        for input in ["needleX", "Xneedle", "needle", "xneedlex", ""] {
            assert_eq!(ids(&candidate, input), ids(&fixed, input), "{input:?}");
        }
    }
}
