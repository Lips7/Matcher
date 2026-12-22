use crate::{Matcher, Transform};

fn dictionary(extra: &str) -> Matcher {
    let builder = (0..128).fold(Matcher::builder(), |builder, i| {
        builder.add_expression(
            i + 10,
            Transform::NORMALIZE,
            format!("common&tag{i:03}~blocked"),
        )
    });
    builder
        .add_expression(3, Transform::NORMALIZE, extra)
        .build()
        .unwrap()
}

#[test]
fn verify_candidates_after_all_evidence_including_late_vetoes() {
    let matcher = dictionary("common&other~tag001");
    assert!(matcher.compiled.anchor_plan().is_some());
    for (text, expected) in [
        ("tag001 TAG001 common other tag002", &[11, 12][..]),
        ("common tag001 blocked", &[]),
        ("other common tag002", &[3, 12]),
        ("common blocked other", &[3]),
        ("tag002", &[]),
        ("common tag001", &[11]),
    ] {
        let mut ids: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, expected);
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(matcher.find(text).is_some(), !expected.is_empty());
        let any = matcher.find_any(text);
        assert_eq!(any.is_some(), !expected.is_empty());
        if let Some(hit) = any {
            assert!(expected.contains(&hit));
        }
    }
}

#[test]
fn a_proven_witness_can_finish_before_late_vetoes() {
    let gated = dictionary("common&other~tag001");
    assert!(!gated.compiled.anchor_plan().unwrap()[0].early_witness);
    let direct = dictionary("tag001");
    assert!(direct.compiled.anchor_plan().unwrap()[0].early_witness);
    let text = format!("common tag001{}blocked", " common tag002".repeat(1000));
    assert_eq!(direct.find_any(&text), Some(3));
    assert_eq!(direct.match_ids(&text), [3]);
    assert!(!gated.is_match(&text));
    assert!(gated.find_all(&text).is_empty());
}

#[test]
fn anchored_results_ignore_prior_matcher_vetoes() {
    let other = Matcher::builder()
        .add_expression(1, Transform::NONE, "common~blocked")
        .build()
        .unwrap();
    let matcher = dictionary("common&other~tag001");
    // Reuse the same thread's scratch. The first local rule was vetoed
    // by the previous matcher, but this scan has its own final evidence.
    assert!(other.match_ids("common blocked").is_empty());
    assert_eq!(matcher.find_any("common other").unwrap(), 3);
    assert_eq!(matcher.match_ids("common other")[0], 3);
    assert!(matcher.match_ids("common").is_empty());
}

#[test]
fn positional_anchors_project_and_rank_surviving_rules() {
    let matcher = dictionary("common&other~tag001");
    // Both proofs start at the same source offset. The earlier end wins,
    // even though the corresponding rule has the larger ID.
    let text = "🙂ＣＯＭＭＯＮ TAG002 other tag002";
    let first = matcher.find(text).unwrap();
    assert_eq!(first.id, 12);
    assert_eq!(&text[first.start..first.end], "ＣＯＭＭＯＮ TAG002");
    let late = format!("{text} blocked");
    let other = matcher.find(&late).unwrap();
    assert_eq!(other.id, 3);
    assert_eq!(&late[other.start..other.end], "ＣＯＭＭＯＮ TAG002 other");
    assert!(matcher.find(&format!("{late} tag001")).is_none());
}

#[test]
fn guards_alternatives_and_conflicting_thresholds_use_regular_evidence() {
    for expression in ["common&other|else", "common{2,}&other", r"common&\bother"] {
        assert!(dictionary(expression).compiled.anchor_plan().is_none());
    }
}

#[test]
fn multiple_anchor_groups_match_regular_evidence() {
    let build = |fallback| {
        let mut builder = Matcher::builder();
        for (group, transform) in [Transform::NONE, Transform::NORMALIZE]
            .into_iter()
            .enumerate()
        {
            for i in 0..96 {
                builder = builder.add_expression(
                    (group * 100 + i) as u32,
                    transform,
                    format!("common{{2,}}&tag{i:03}~blocked"),
                );
            }
        }
        if fallback {
            builder = builder.add_expression(999, Transform::NONE, r"\bnever");
        }
        builder.build().unwrap()
    };
    let anchored = build(false);
    let regular = build(true);
    assert_eq!(anchored.compiled.anchor_plan().unwrap().len(), 2);
    assert!(regular.compiled.anchor_plan().is_none());

    // Dense hits exercise the lane scanner. The first threshold spans
    // expanded input and the final veto may appear in another block.
    let dense = format!(
        "🙂ＣＯＭＭＯＮ tag001 {}ＴＡＧ００２",
        " common tag003 ".repeat(800)
    );
    let veto = format!("{dense} blocked");
    for text in [
        dense.as_str(),
        veto.as_str(),
        "",
        "common tag001",
        "common common tag001",
        "🙂ＣＯＭＭＯＮ tag002 common ＴＡＧ００１",
        "common tag003 common blocked",
        "ＣＯＭＭＯＮ ＴＡＧ００４ ＣＯＭＭＯＮ ＢＬＯＣＫＥＤ",
        "tag002 common tag001 common tag002",
    ] {
        let ids = |matcher: &Matcher| {
            let mut ids = matcher.match_ids(text).to_vec();
            ids.sort_unstable();
            ids
        };
        let positions = |matcher: &Matcher| {
            let mut hits: Vec<_> = matcher
                .find_all(text)
                .into_iter()
                .map(|hit| (hit.id, hit.start, hit.end))
                .collect();
            hits.sort_unstable();
            hits
        };
        let expected = ids(&regular);
        assert_eq!(ids(&anchored), expected, "{text}");
        assert_eq!(positions(&anchored), positions(&regular), "{text}");
        let first = |matcher: &Matcher| matcher.find(text).map(|h| (h.id, h.start, h.end));
        assert_eq!(first(&anchored), first(&regular), "{text}");
        assert_eq!(anchored.is_match(text), !expected.is_empty());
        let any = anchored.find_any(text);
        assert_eq!(any.is_some(), !expected.is_empty());
        if let Some(id) = any {
            assert!(expected.contains(&id));
        }
    }
}
