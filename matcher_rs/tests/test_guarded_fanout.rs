use matcher_rs::{Matcher, Transform};

fn matcher(builder: matcher_rs::MatcherBuilder) -> Matcher {
    builder
        .add_expression(0, Transform::NONE, r"\bneedle")
        .add_expression(1, Transform::NONE, r"needle\b")
        .add_expression(2, Transform::NONE, r"\bneedle\b")
        .add_expression(3, Transform::NONE, "needle")
        .add_expression(4, Transform::NONE, r"\bneedle")
        .add_expression(5, Transform::NONE, r"needle\b")
        .add_expression(6, Transform::NONE, r"\bneedle\b")
        .add_expression(7, Transform::NONE, "needle")
        .build()
        .unwrap()
}

#[test]
fn guarded_fanout_unions_boundary_classes_across_repeated_hits() {
    let candidate = matcher(Matcher::builder());
    let input = "needleX Xneedle needle";
    let ids = |matcher: &Matcher, input: &str| {
        let mut ids: Vec<_> = matcher.match_ids(input);
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids(&candidate, input), [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(ids(&candidate, "needleX Xneedle"), [0, 1, 3, 4, 5, 7]);
    assert!(candidate.is_match("Xneedle"));
    assert_eq!(ids(&candidate, "Xneedle"), [1, 3, 5, 7]);

    let long_input = format!("{} needleX Xneedle", " filler".repeat(4_096));
    let first = candidate.find(&long_input).unwrap();
    let start = long_input.find("needle").unwrap();
    assert_eq!(first.start..first.end, start..start + 6);
    assert_eq!(first.id, 0);
}

#[test]
fn all_guarded_fanout_does_not_prove_existence_without_a_boundary_hit() {
    let candidate = Matcher::builder()
        .add_expression(0, Transform::NONE, r"\bneedle")
        .add_expression(1, Transform::NONE, r"needle\b")
        .add_expression(2, Transform::NONE, r"\bneedle\b")
        .add_expression(3, Transform::NONE, r"\bneedle")
        .add_expression(4, Transform::NONE, r"needle\b")
        .add_expression(5, Transform::NONE, r"\bneedle\b")
        .add_expression(6, Transform::NONE, r"\bneedle")
        .add_expression(7, Transform::NONE, r"needle\b")
        .build()
        .unwrap();
    assert!(!candidate.is_match("xneedlex"));
    assert!(candidate.match_ids("xneedlex").is_empty());
}

#[test]
fn expanded_spelling_keeps_left_and_right_guards_on_separate_hits() {
    let mut builder = Matcher::builder();
    for id in 0..9 {
        let expression = [r"\bss", r"ss\b", r"\bss\b"][(id % 3) as usize];
        builder = builder.add_expression(id, Transform::NORMALIZE, expression);
    }
    let matcher = builder.build().unwrap();
    let mut ids = matcher.match_ids("xß ßx");
    ids.sort_unstable();
    assert_eq!(ids, [0, 1, 3, 4, 6, 7]);
    assert_eq!(matcher.match_ids("xß ß").len(), 9);
}

#[test]
fn raw_thresholds_and_guards() {
    for (expression, text, expected) in [
        ("aba{2,}", "ababa", Some(0..5)),
        ("猫猫{2,}", "猫猫猫", Some(0..9)),
        (r"\baba\b{2,}", "xaba aba aba", Some(5..12)),
        (r"\baba\b{2,}", "xaba aba", None),
        ("aba{2,}", "aba", None),
        (r"\baba\b", "xaba aba", Some(5..8)),
        (r"\baba\b", "xaba", None),
        ("aba", "xaba", Some(1..4)),
        ("aba~veto", "aba veto", None),
    ] {
        let matcher = Matcher::builder()
            .add_expression(7, Transform::NONE, expression)
            .build()
            .unwrap();
        assert_eq!(
            matcher.match_ids(text).len(),
            usize::from(expected.is_some())
        );
        assert_eq!(matcher.find(text).map(|hit| hit.start..hit.end), expected);
    }
}

#[test]
fn guarded_subscribers_choose_first_accepted_rule() {
    let matcher = Matcher::builder()
        .add_expression(1, Transform::NONE, r"\baba\b")
        .add_expression(2, Transform::NONE, "aba")
        .add_expression(3, Transform::NONE, r"aba\b")
        .add_expression(4, Transform::NONE, "aba")
        .add_expression(5, Transform::NONE, "aba")
        .add_expression(6, Transform::NONE, "aba")
        .add_expression(7, Transform::NONE, "aba")
        .add_expression(8, Transform::NONE, "aba")
        .add_expression(9, Transform::NONE, "aba")
        .build()
        .unwrap();
    let first = matcher.find("xaba aba").unwrap();
    assert_eq!((first.id, first.start, first.end), (2, 1, 4));
}
