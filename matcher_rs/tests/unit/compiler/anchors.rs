use crate::{Matcher, Transform, search::IdScan};

#[test]
fn merged_identity_preserves_local_plans() {
    let matcher = (0..8)
        .fold(Matcher::builder(), |b, i| {
            b.add_expression(i, Transform::NONE, format!("common&tag{i}~blocked"))
        })
        .add_literal(10, Transform::NORMALIZE, "extra")
        .build()
        .unwrap();
    let text = "common tag1 extra";
    let [merged] = matcher.general().input_groups(text, None, false) else {
        panic!("expected an identity group");
    };
    assert!(merged.local_anchors().is_some() && merged.local_masks().is_some());
    for len in [63, 64, 65] {
        let doc = format!("{text:len$}");
        let mut ids = matcher.match_ids(&doc);
        ids.sort_unstable();
        assert_eq!(ids, [1, 10]);
        assert_eq!(matcher.find(&doc).unwrap().range(), 0..11);
    }
    assert_eq!(matcher.match_ids("common tag1 extra blocked"), [10]);
}

#[test]
fn merged_identity_keeps_companion_vetoes_and_counts() {
    for counted in [false, true] {
        let matcher = (0..8)
            .fold(Matcher::builder(), |b, i| {
                let transform = if i % 2 == 0 {
                    Transform::NONE
                } else {
                    Transform::DELETE | Transform::NORMALIZE
                };
                let count = if counted { "{2,}" } else { "" };
                b.add_expression(i, transform, format!("gate&key{i:02}{count}~blocked"))
            })
            .build()
            .unwrap();
        let [merged] = matcher.general().input_groups("gatekey07", None, false) else {
            panic!("expected an identity group");
        };
        assert!(merged.local_anchors().is_some());
        assert_eq!(merged.local_masks().is_some(), !counted);

        let tail = if counted { "key07key07" } else { "key07" };
        let unchanged = format!("gate{tail}");
        let changed = format!("猫ＧＡＴＥ{tail}");
        let vetoed = format!("{unchanged}bl-ocked");
        assert_eq!(matcher.match_ids(&unchanged), [7]);
        let hit = matcher.find(&changed).unwrap();
        assert_eq!((hit.id, hit.range()), (7, 3..changed.len()));
        assert!(matcher.match_ids(&vetoed).is_empty());
        assert!(matcher.find_all(&vetoed).is_empty());
    }
}

#[test]
fn local_plans_keep_companion_vetoes_and_global_rule_ids() {
    let mut rules = Vec::new();
    for i in 0..16 {
        rules.push((3 * i, Transform::NONE, format!("gate&item{i:02}~stop")));
        rules.push((
            3 * i + 1,
            Transform::NORMALIZE,
            format!("common&tag{i:02}~blocked"),
        ));
    }
    // One positive can still have a veto supplied by a different view.
    rules.push((
        2,
        Transform::NORMALIZE | Transform::DELETE,
        "signal~veto".into(),
    ));
    let combined = rules
        .iter()
        .fold(Matcher::builder(), |b, (id, t, s)| {
            b.add_expression(*id, *t, s)
        })
        .build()
        .unwrap();
    let raw = combined
        .general()
        .groups
        .iter()
        .find(|g| g.pipeline == Transform::NONE)
        .unwrap();
    assert!(raw.local_masks().is_some() && raw.local_anchors().is_some());
    for g in &combined.general().groups {
        if g.pipeline != Transform::NONE {
            assert!(g.local_masks().is_none() && g.local_anchors().is_none());
        }
    }
    let singles: Vec<_> = rules
        .iter()
        .map(|(id, t, s)| {
            Matcher::builder()
                .add_expression(*id, *t, s)
                .build()
                .unwrap()
        })
        .collect();
    let late = format!(
        "signal gate item03 ＣＯＭＭＯＮ tag04 {}v-e-t-o",
        " ".repeat(4096)
    );
    for doc in [
        "gate item01",
        "signal ＶＥＴＯ",
        "signal v-e-t-o",
        "signal",
        &late,
        "ＣＯＭＭＯＮ tag03 gate item01 stop",
        "gate item00 tag02 common blocked",
        "miss",
    ] {
        let mut expected: Vec<_> = singles.iter().filter_map(|m| m.find(doc)).collect();
        expected.sort_by_key(|hit| hit.id);
        let mut actual = combined.find_all(doc);
        actual.sort_by_key(|hit| hit.id);
        assert_eq!(actual, expected, "{doc}");
        let mut ids = combined.match_ids(doc);
        ids.sort_unstable();
        assert_eq!(ids, expected.iter().map(|m| m.id).collect::<Vec<_>>());
        assert_eq!(
            combined.find(doc),
            expected
                .iter()
                .min_by_key(|m| (m.start, m.end, m.id))
                .copied()
        );
        assert_eq!(combined.is_match(doc), !ids.is_empty());
        assert!(
            combined
                .find_any(doc)
                .map_or(ids.is_empty(), |id| ids.contains(&id))
        );
    }
}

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
    assert!(matcher.general().groups[0].local_anchors().is_some());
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
    let direct = dictionary("tag001");
    assert_eq!(
        gated.general().groups[0].local_anchors().unwrap().witness,
        IdScan::Buffered
    );
    assert_eq!(
        direct.general().groups[0].local_anchors().unwrap().witness,
        IdScan::Immediate
    );
    let text = format!("common tag001{}blocked", " common tag002".repeat(1000));
    // A direct witness can leave an earlier tag nomination undrained.
    // The next document has its partner but not the tag.
    assert_eq!(direct.find_any("tag002 tag001"), Some(3));
    assert!(direct.match_ids("common").is_empty());
    assert_eq!(direct.find_any(&text), Some(3));
    assert_eq!(direct.match_ids(&text), [3]);
    assert!(!gated.is_match(&text));
    assert!(gated.find_all(&text).is_empty());
}

#[test]
fn anchored_conjunction_needs_every_count_and_no_pending_veto() {
    let matcher = dictionary("common&other{2,}");
    assert_eq!(
        matcher.general().groups[0].local_anchors().unwrap().witness,
        IdScan::Progressive
    );
    // Both the first 384-byte flush and the next 8192-byte block can
    // split the final term. The suffix vetoes every other nomination.
    let tail = format!("{}blocked", " tag001".repeat(1400));
    for length in
        std::iter::once(0).chain([384, 8576].into_iter().flat_map(|cut| cut - 18..=cut + 1))
    {
        let gap = ".".repeat(length);
        for (doc, hit) in [
            (format!("COMMON other{gap}other{tail}"), true),
            (format!("otherother{gap}common{tail}"), true),
            (format!("common{gap}other{tail}"), false),
            (format!("other{gap}other{tail}"), false),
        ] {
            let expected = hit.then_some(3);
            assert_eq!(matcher.find_any(&doc), expected);
            assert_eq!(matcher.is_match(&doc), hit);
            assert_eq!(matcher.match_ids(&doc), expected.as_slice());
            assert_eq!(matcher.find(&doc).map(|m| m.id), expected);
        }
    }
    // A full lane forces replay after the initial flush. A late positive
    // must still complete the pending nomination exactly once.
    let dense = dictionary("common&x{2,}");
    let run = "x".repeat(10_000);
    assert_eq!(dense.find_any(&run), None);
    let late = format!("{run} common");
    assert_eq!(dense.find_any(&late), Some(3));
    assert_eq!(dense.match_ids(&late), [3]);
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
        assert!(
            dictionary(expression).general().groups[0]
                .local_anchors()
                .is_none()
        );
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
    assert!(
        anchored
            .general()
            .groups
            .iter()
            .all(|g| g.targets.is_empty())
    );
    let regular = build(true);
    assert_eq!(
        anchored
            .general()
            .groups
            .iter()
            .filter(|g| g.local_anchors().is_some())
            .count(),
        2
    );
    assert!(matches!(
        anchored.general().input,
        crate::compiler::InputPlan::Separate
    ));
    assert!(
        regular
            .general()
            .groups
            .iter()
            .any(|g| g.local_anchors().is_none())
    );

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

#[test]
fn local_anchors_preserve_source_ranges_with_shared_delete_prefix() {
    let pipelines = [
        Transform::NONE,
        Transform::NORMALIZE,
        Transform::DELETE,
        Transform::DELETE | Transform::NORMALIZE,
    ];
    let mut builder = Matcher::builder();
    for (group, pipeline) in pipelines.into_iter().enumerate() {
        for key in 0..16 {
            builder = builder.add_expression(
                (group * 16 + key) as u32,
                pipeline,
                format!("the&key{group}{key:02}~blocked"),
            );
        }
    }
    let matcher = builder.build().unwrap();
    let delete = matcher
        .general()
        .groups
        .iter()
        .find(|group| group.pipeline == Transform::DELETE)
        .unwrap();
    assert!(delete.local_anchors().is_some());
    assert!(!matcher.general().shared_prefixes.is_empty());

    for (prefix, body) in [
        ("".to_owned(), "thekey207"),
        ("".to_owned(), "t-hekey207"),
        ("x".repeat(128), "thekey207"),
        ("猫".repeat(90), "t-hekey207"),
    ] {
        let text = format!("{prefix}{body}");
        let expected = crate::Match {
            id: 39,
            start: prefix.len(),
            end: text.len(),
        };
        assert_eq!(matcher.find(&text), Some(expected));
        let mut positions = matcher.find_all(&text);
        positions.sort_unstable_by_key(|hit| hit.id);
        assert_eq!(positions, [expected]);
        assert_eq!(matcher.match_ids(&text), [39]);
        let vetoed = format!("{text} bl-ocked");
        assert!(matcher.find(&vetoed).is_none());
        assert!(matcher.find_all(&vetoed).is_empty());
    }
}

#[test]
fn anchor_fanout_three_rejects_and_four_admits_distributed_anchors() {
    for count in [3usize, 4] {
        let matcher = (0..count)
            .fold(Matcher::builder(), |b, id| {
                b.add_expression(id as u32, Transform::NONE, format!("gate&key{id:02}~stop"))
            })
            .build()
            .unwrap();
        assert_eq!(
            matcher.general().groups[0].local_anchors().is_some(),
            count == 4
        );
        let hit = matcher.find("gate key02").unwrap();
        assert_eq!((hit.id, hit.start, hit.end), (2, 0, 10));
        assert_eq!(matcher.find_all("gate key02").len(), 1);
        assert!(matcher.find_all("gate key02 stop").is_empty());
    }
}

#[test]
fn anchored_groups_keep_targets_for_direct_and_joined_queries() {
    let norm = Transform::NORMALIZE;
    let base = (0..8).fold(Matcher::builder(), |b, i| {
        b.add_expression(i, norm, format!("gate&key{i}~stop"))
    });
    let direct = (8..18)
        .fold(base, |b, i| b.add_literal(i, norm, format!("tag{i}")))
        .build()
        .unwrap();
    let group = direct.general().direct_majority().unwrap();
    assert!(group.local_anchors().is_some());
    assert!(!group.targets.is_empty());
    assert_eq!(direct.find("tag8 gate key1").unwrap().id, 8);
    assert_eq!(direct.find_any("tag8"), Some(8));

    let joined = (0..8)
        .fold(Matcher::builder(), |b, i| {
            let view = if i % 2 == 0 {
                norm
            } else {
                norm | Transform::DELETE
            };
            b.add_expression(i, view, format!("gate&key{i}~stop"))
        })
        .build()
        .unwrap();
    let text = "gate key-1 key-2";
    let merged = joined.general().joined_index(text).unwrap();
    assert!(merged.local_anchors().is_some());
    assert!(!merged.targets.is_empty());
    assert_eq!(joined.match_ids(text), [1]);
    assert_eq!(joined.find(text).unwrap().range(), 0..10);
    assert!(joined.find_all("gate key-1 st-op").is_empty());
}

#[test]
fn counted_anchors_can_finish_in_the_opposite_order() {
    let matcher = (0..8)
        .fold(Matcher::builder(), |b, i| {
            b.add_expression(i, Transform::NONE, format!("gate&k{i}{{2,}}~stop"))
        })
        .build()
        .unwrap();
    assert!(matcher.general().groups[0].local_anchors().is_some());
    let text = "gate k0 k1 k1 k0 k2";
    let mut hits = matcher.find_all(text);
    hits.sort_unstable_by_key(|hit| hit.id);
    assert_eq!(hits.len(), 2);
    assert_eq!((hits[0].id, hits[0].range()), (0, 0..16));
    assert_eq!((hits[1].id, hits[1].range()), (1, 0..13));
    assert_eq!(matcher.find(text), Some(hits[1]));
    assert!(matcher.find_all(&format!("{text} stop")).is_empty());
}
