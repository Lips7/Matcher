use matcher_rs::{ProcessType, SimpleMatcher};

fn matcher(builder: matcher_rs::SimpleMatcherBuilder) -> SimpleMatcher {
    builder
        .add_word(ProcessType::NONE, 0, r"\bneedle")
        .add_word(ProcessType::NONE, 1, r"needle\b")
        .add_word(ProcessType::NONE, 2, r"\bneedle\b")
        .add_word(ProcessType::NONE, 3, "needle")
        .add_word(ProcessType::NONE, 4, r"\bneedle")
        .add_word(ProcessType::NONE, 5, r"needle\b")
        .add_word(ProcessType::NONE, 6, r"\bneedle\b")
        .add_word(ProcessType::NONE, 7, "needle")
        .build()
        .unwrap()
}

#[test]
fn guarded_fanout_unions_boundary_classes_across_repeated_hits() {
    let candidate = matcher(SimpleMatcher::builder());
    let input = "needleX Xneedle needle";
    let ids = |matcher: &SimpleMatcher, input: &str| {
        let mut ids: Vec<_> = matcher
            .process(input)
            .into_iter()
            .map(|hit| hit.word_id)
            .collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids(&candidate, input), [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(ids(&candidate, "needleX Xneedle"), [0, 1, 3, 4, 5, 7]);
    assert!(candidate.is_match("Xneedle"));
    assert_eq!(ids(&candidate, "Xneedle"), [1, 3, 5, 7]);

    #[cfg(feature = "_bench")]
    {
        let fixed = matcher(SimpleMatcher::builder().with_fixed_plan());
        assert_eq!(ids(&candidate, input), ids(&fixed, input));
        assert_eq!(candidate.is_match("Xneedle"), fixed.is_match("Xneedle"));
        assert_eq!(ids(&candidate, "Xneedle"), ids(&fixed, "Xneedle"));
        let long_input = format!("{} needleX Xneedle", " filler".repeat(4_096));
        let candidate_first = candidate.find_first_match(&long_input).unwrap();
        assert_eq!(
            candidate_first,
            fixed.find_first_match(&long_input).unwrap()
        );
        assert_eq!(
            (candidate_first.start..candidate_first.end),
            long_input.find("needle").unwrap()..long_input.find("needle").unwrap() + 6
        );
        assert_eq!(candidate_first.result.word_id, 0);
        for input in ["needleX", "Xneedle", "needle", "xneedlex", ""] {
            assert_eq!(ids(&candidate, input), ids(&fixed, input), "{input:?}");
        }
    }
}

#[test]
fn all_guarded_fanout_does_not_prove_existence_without_a_boundary_hit() {
    let candidate = SimpleMatcher::builder()
        .add_word(ProcessType::NONE, 0, r"\bneedle")
        .add_word(ProcessType::NONE, 1, r"needle\b")
        .add_word(ProcessType::NONE, 2, r"\bneedle\b")
        .add_word(ProcessType::NONE, 3, r"\bneedle")
        .add_word(ProcessType::NONE, 4, r"needle\b")
        .add_word(ProcessType::NONE, 5, r"\bneedle\b")
        .add_word(ProcessType::NONE, 6, r"\bneedle")
        .add_word(ProcessType::NONE, 7, r"needle\b")
        .build()
        .unwrap();
    assert!(!candidate.is_match("xneedlex"));
    assert!(candidate.process("xneedlex").is_empty());
}
