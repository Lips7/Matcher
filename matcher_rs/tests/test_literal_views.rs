#[path = "literal_views/first.rs"]
mod first;
#[path = "literal_views/shared_prefix.rs"]
mod shared_prefix;

#[test]
fn long_ascii_views_match_independent_literal_proofs() {
    use matcher_rs::{Matcher, Transform as P};

    let mut rules = Vec::new();
    for pipeline in [P::DELETE, P::NORMALIZE] {
        for word in [
            "alpha",
            "alphabet",
            "pha",
            "alpha",
            "ffi",
            "fi",
            "f",
            "i",
            "omega",
            // Push each group past the 63-byte Shift-And budget.
            "distantmarker",
            "unrelatedmarker",
            "anothermarker",
        ] {
            rules.push((rules.len() as u32 + 1, pipeline, word));
        }
    }
    let mut builder = Matcher::builder();
    let mut singles = Vec::new();
    for &(id, pipeline, word) in &rules {
        builder = builder.add_literal(id, pipeline, word);
        singles.push(
            Matcher::builder()
                .add_literal(id, pipeline, word)
                .build()
                .unwrap(),
        );
    }
    let combined = builder.build().unwrap();
    let texts = [
        format!("{}al{}phabet omega", "-".repeat(80), "-".repeat(96)),
        format!("{}ﬃ ALPHABET alpha OMEGA", "x".repeat(80)),
        "alphabet alpha ﬃ omega ".repeat(80),
        format!("{}omega ALPHA", "x".repeat(128)),
        // A clean middle sample must not hide edits near the end.
        format!("{}al-phabet ﬃ", "x".repeat(8192)),
        "x".repeat(128),
    ];
    for text in texts {
        // Each single-rule matcher supplies its own original-byte projection.
        let mut expected: Vec<_> = singles
            .iter()
            .filter_map(|single| single.find(&text))
            .map(|hit| (hit.start, hit.end, hit.id))
            .collect();
        expected.sort_unstable();
        assert_eq!(
            combined.find(&text).map(|hit| (hit.start, hit.end, hit.id)),
            expected.first().copied(),
            "{text:?}"
        );
        let mut proofs = Vec::new();
        combined.find_all_into(&text, &mut proofs);
        let mut actual: Vec<_> = proofs
            .iter()
            .map(|hit| (hit.start, hit.end, hit.id))
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{text:?}");
        let mut ids = vec![u32::MAX];
        combined.match_ids_into(&text, &mut ids);
        ids.sort_unstable();
        let mut expected_ids: Vec<_> = expected.iter().map(|&(_, _, id)| id).collect();
        expected_ids.sort_unstable();
        assert_eq!(ids, expected_ids, "{text:?}");
    }
}
