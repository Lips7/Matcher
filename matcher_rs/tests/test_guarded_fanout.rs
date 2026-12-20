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

    let long_input = format!("{} needleX Xneedle", " filler".repeat(4_096));
    let first = candidate.find_first_match(&long_input).unwrap();
    let start = long_input.find("needle").unwrap();
    assert_eq!(first.start..first.end, start..start + 6);
    assert_eq!(first.result.word_id, 0);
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

#[test]
fn raw_thresholds_and_guards() {
    for (expression, text, expected) in [
        ("aba&aba", "ababa", Some(0..5)),
        (r"\baba\b&\baba\b", "xaba aba aba", Some(5..12)),
        (r"\baba\b&\baba\b", "xaba aba", None),
        ("aba&aba", "aba", None),
        (r"\baba\b", "xaba aba", Some(5..8)),
        (r"\baba\b", "xaba", None),
        ("aba", "xaba", Some(1..4)),
        ("aba~veto", "aba veto", None),
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(ProcessType::NONE, 7, expression)
            .build()
            .unwrap();
        assert_eq!(matcher.process(text).len(), usize::from(expected.is_some()));
        assert_eq!(
            matcher.find_first_match(text).map(|hit| hit.start..hit.end),
            expected
        );
    }
}

#[test]
fn guarded_subscribers_choose_first_accepted_rule() {
    let matcher = SimpleMatcher::builder()
        .add_word(ProcessType::NONE, 1, r"\baba\b")
        .add_word(ProcessType::NONE, 2, "aba")
        .add_word(ProcessType::NONE, 3, r"aba\b")
        .add_word(ProcessType::NONE, 4, "aba")
        .add_word(ProcessType::NONE, 5, "aba")
        .add_word(ProcessType::NONE, 6, "aba")
        .add_word(ProcessType::NONE, 7, "aba")
        .add_word(ProcessType::NONE, 8, "aba")
        .add_word(ProcessType::NONE, 9, "aba")
        .build()
        .unwrap();
    let first = matcher.find_first_match("xaba aba").unwrap();
    assert_eq!((first.result.word_id, first.start, first.end), (2, 1, 4));
}
