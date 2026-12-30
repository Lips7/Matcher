use super::{Compiled, Scratch};
use crate::{RuleKind, Transform, compiler::RuleSpec};
use std::ops::ControlFlow;

fn rule(id: u32, transform: Transform, text: &str) -> RuleSpec<'_> {
    RuleSpec {
        id,
        transform,
        kind: RuleKind::Expression,
        text: text.into(),
    }
}

#[test]
fn completed_raw_group_can_settle_a_veto_before_normalization() {
    let c = Compiled::build(vec![
        rule(17, Transform::NONE, r"\bFoo\b~STOP"),
        rule(31, Transform::NORMALIZE, "foo&bar"),
    ])
    .unwrap();
    assert!(c.combined_index().is_some());
    let mut scratch = Scratch::new();
    let pad = ".".repeat(4096);
    // The raw rule can only settle after its entire view. A successful
    // search here avoids the final pending-nomination pass in any().
    assert_eq!(
        c.search(&format!("Foo{pad}stop"), &mut scratch, None),
        ControlFlow::Break(0)
    );
    for (head, tail, expected) in [
        ("Foo", "stop", &[17][..]),
        ("Foo", "STOP", &[]),
        ("foo", "BAR", &[31]),
        ("Foo", "STOP BAR", &[31]),
        ("Foo", "stop BAR", &[17, 31]),
        ("FooZ", "stop", &[]),
    ] {
        let text = format!("{head}{pad}{tail}");
        assert_eq!(c.is_match(&text), !expected.is_empty());
        let hit = c.find_any(&text);
        assert_eq!(hit.is_some(), !expected.is_empty());
        if let Some(id) = hit {
            assert!(expected.contains(&id));
        }
        let mut ids = Vec::new();
        c.append_match_ids(&text, &mut ids);
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }
}

#[test]
fn companion_view_can_still_supply_the_veto() {
    let c = Compiled::build(vec![rule(17, Transform::DELETE, r"\bFoo\b~STOP")]).unwrap();
    assert!(c.combined_index().is_none());
    let pad = ".".repeat(4096);
    assert_eq!(c.find_any(&format!("Foo{pad}stop")), Some(17));
    assert_eq!(c.find_any(&format!("Foo{pad}S.T.O.P")), None);
}

fn check_ids(compiled: &Compiled, text: &str, expected: &[u32]) {
    let mut ids = Vec::new();
    compiled.append_match_ids(text, &mut ids);
    ids.sort_unstable();
    assert_eq!(ids, expected, "{text}");
}

#[test]
fn shared_vetoes_still_reach_other_rule_blocks() {
    // Alternate large and small dictionaries on the same thread. A veto
    // can set a destination bit before another veto visits the same block.
    for n in [65, 15, 16, 17, 63, 64] {
        let ids = (0..n).map(|i| 17 + i * 7).collect::<Vec<_>>();
        let specs = ids
            .iter()
            .enumerate()
            .map(|(i, &id)| {
                let view = if i % 2 == 0 {
                    Transform::NONE
                } else {
                    Transform::NORMALIZE
                };
                let expr = if i == 0 || i + 1 == ids.len() {
                    r"\bgo\b&one&two~stop~pause"
                } else {
                    r"\bgo\b&one&two~stop"
                };
                rule(id, view, expr)
            })
            .collect();
        let c = Compiled::build(specs).unwrap();
        assert!(c.facts.masks.is_some());
        assert!(!c.joint_fold().unwrap().early_witness);
        check_ids(&c, "go one", &[]);
        check_ids(&c, "go one two pause", &ids[1..ids.len() - 1]);
        // For 65 rules, pause already vetoed the only rule in the last
        // block. The shared stop must nevertheless veto every earlier rule.
        check_ids(&c, "go one two pause stop", &[]);
        check_ids(&c, "go one two stop stop", &[]);
        check_ids(
            &c,
            "go one two STOP",
            &ids.iter().step_by(2).copied().collect::<Vec<_>>(),
        );
        let long = "go one two ".repeat(400);
        let late = format!("{long}stop");
        assert!(c.is_match(&long));
        assert!(ids.contains(&c.find_any(&long).unwrap()));
        assert!(!c.is_match(&late));
        assert_eq!(c.find_any(&late), None);
        check_ids(&c, &late, &[]);
        check_ids(&c, &long, &ids);
    }
}

#[test]
fn joined_masks_keep_aliases_counts_and_opposite_uses_separate() {
    let mut c = Compiled::build(vec![
        rule(2, Transform::NONE, r"\bCat\b|kit&ß~DENY"),
        rule(7, Transform::NORMALIZE, r"\bcat\b|kit&s{2}~deny"),
        rule(11, Transform::NONE, "DENY~ß"),
        rule(21, Transform::NORMALIZE, r"deny~\bcat\b|kit"),
    ])
    .unwrap();
    assert!(!c.combined_index().unwrap().raw_words.is_empty());
    let cases: &[(&str, &[u32])] = &[
        ("Cat ß", &[2, 7]),
        ("CAT ß", &[7]),
        ("Cat ss", &[7]),
        ("xCat ß", &[]),
        ("kit ß", &[2, 7]),
        ("Cat ßs", &[2]),
        ("Cat ß deny", &[2]),
        ("Cat ß DENY", &[]),
        ("DENY", &[11, 21]),
        ("ß DENY", &[21]),
        ("CAT DENY", &[11]),
    ];
    for &(text, expected) in cases {
        check_ids(&c, text, expected);
    }
    assert!(c.facts.masks.take().is_some());
    for &(text, expected) in cases {
        check_ids(&c, text, expected);
    }
}

#[test]
fn fourth_required_fact_keeps_the_ordinary_joined_scan() {
    let c = Compiled::build(vec![
        rule(12, Transform::NONE, r"\bone\b&two&three&four~stop"),
        rule(31, Transform::NORMALIZE, r"\bhelp\b&me"),
    ])
    .unwrap();
    assert!(c.joint_fold().is_some());
    assert!(c.facts.masks.is_none());
    check_ids(&c, "one two three HELP ME", &[31]);
    check_ids(&c, "one two three four HELP ME", &[12, 31]);
    check_ids(&c, "one two three four stop", &[]);
}

#[test]
fn stable_spelling_can_finish_a_counted_veto_in_the_raw_scope() {
    let c = Compiled::build(vec![
        rule(17, Transform::NONE, "foo{2,}~stop"),
        rule(31, Transform::NORMALIZE, "foo&bar"),
    ])
    .unwrap();
    assert!(c.combined_index().unwrap().raw_words.is_empty());
    assert!(c.groups[0].local_masks().is_none());
    let pad = ".".repeat(1536);
    let mut scratch = Scratch::new();
    for (tail, result) in [
        ("STOP", ControlFlow::Break(0)),
        ("stop BAR", ControlFlow::Break(1)),
        ("stop", ControlFlow::Continue(())),
    ] {
        let text = format!("foofoo{pad}{tail}");
        assert_eq!(c.search(&text, &mut scratch, None), result);
    }
}

#[test]
fn block_selection_depends_on_shared_words_not_dictionary_size() {
    fn build(n: usize, make: impl Fn(usize) -> String) -> Compiled {
        let expressions = (0..n).map(make).collect::<Vec<_>>();
        let rules = expressions
            .iter()
            .enumerate()
            .map(|(i, text)| {
                let view = if i % 2 == 0 {
                    Transform::NONE
                } else {
                    Transform::NORMALIZE
                };
                rule(i as u32 + 1, view, text)
            })
            .collect();
        let compiled = Compiled::build(rules).unwrap();
        assert!(compiled.joint_fold().is_some() || compiled.combined_index().is_some());
        compiled
    }

    // Eight shared words of sixteen rules fit. One more rule adds a
    // ninth word for the raw spelling alone.
    for (n, enabled) in [(128, true), (129, false)] {
        let veto = build(n, |i| format!(r"key{i:03}~\bstop\b"));
        assert_eq!(veto.facts.masks.is_some(), enabled);
        check_ids(&veto, "stop", &[]);
        check_ids(&veto, "key000 stop", &[]);
        check_ids(&veto, "key000 unstoppable", &[1]);
        check_ids(&veto, "key000 key001 STOP", &[1]);

        let required = build(n, |i| format!(r"\bcommon\b&key{i:03}"));
        assert_eq!(required.facts.masks.is_some(), enabled);
        check_ids(&required, "common", &[]);
        check_ids(&required, "key000", &[]);
        check_ids(&required, "common key000", &[1]);
    }

    let unique = build(512, |i| format!(r"\bleft{i:03}\b&right{i:03}"));
    assert!(unique.facts.masks.is_some());
    check_ids(&unique, "left511 right511", &[512]);
}

#[test]
fn folded_source_witness_checks_both_edges_and_discards_speculative_evidence() {
    for remap in [false, true] {
        let exact = if remap { r"\bCat\b" } else { r"\bcat\b" };
        let c = Compiled::build(vec![
            rule(1, Transform::NONE, exact),
            rule(2, Transform::NORMALIZE, r"\bdog\b"),
            rule(3, Transform::NONE, "moon~exit"),
            rule(4, Transform::NORMALIZE, "sun~late"),
            rule(5, Transform::NONE, "aa{2,}&red"),
            rule(6, Transform::NORMALIZE, "ss{2,}"),
            rule(7, Transform::NORMALIZE, "café&blue"),
        ])
        .unwrap();
        let group = if remap {
            c.combined_index().unwrap()
        } else {
            c.joint_fold().unwrap()
        };
        assert!(group.source_witness);
        let raw = if remap { "Cat" } else { "cat" };
        let raw_with_edge = format!("™{raw}");
        let mut scratch = Scratch::new();
        for len in [0usize, 127, 128, 129, 383, 384, 511, 512, 513] {
            for (body, expected) in [
                (raw_with_edge.as_str(), Some(1)),
                ("CAT", None),
                ("DOG™", None),
                ("™DOG", None),
                ("⑴DOG⑴", Some(2)),
                ("Moon", None),
                ("moon EXIT", Some(3)),
                ("moon exit", None),
                ("sun ＬＡＴＥ", None),
                ("SUN", Some(4)),
                ("aaa red™", Some(5)),
                ("aa red™", None),
                ("ßß", Some(6)),
                ("ss ™", None),
                ("ss ＳＳ", Some(6)),
                ("café ＢＬＵＥ", Some(7)),
                ("café BLUE™", Some(7)),
                ("café", None),
            ] {
                let text = format!("{body}{}", ".".repeat(len.saturating_sub(body.len())));
                assert_eq!(c.any(&text, &mut scratch), expected, "{text:?}");
                assert_eq!(c.is_match(&text), expected.is_some(), "{text:?}");
                assert_eq!(c.find_any(&text), expected, "{text:?}");
                check_ids(&c, &text, &expected.into_iter().collect::<Vec<_>>());
            }
        }
    }
}

#[test]
fn position_checks_keep_shared_candidates_and_late_vetoes() {
    use crate::{Matcher, compiler::PositionCheck};

    let rules = [
        (91, Transform::NONE, "cat"),
        (17, Transform::NONE, "cat~rain"),
        (63, Transform::NONE, "cat~snow"),
        (u32::MAX, Transform::NORMALIZE, "blue&red~pink"),
        (5, Transform::NONE, "a{2,}&b"),
        (7, Transform::NONE, "fox~dog"),
        (8, Transform::NONE, "one&two&three~four~five"),
        (0, Transform::NONE, "owl"),
    ];
    let m = rules
        .iter()
        .fold(Matcher::builder(), |builder, &(id, t, s)| {
            builder.add_expression(id, t, s)
        })
        .build()
        .unwrap();
    let check = |id| {
        let compiled = m.compiled.general_rules();
        let rule = compiled.iter().position(|r| r.id() == id).unwrap();
        let fact = m.compiled.facts.conditions(compiled, rule)[0];
        m.compiled.facts.position_check(fact)
    };
    assert!(matches!(check(17), PositionCheck::General));
    assert!(matches!(
        check(u32::MAX),
        PositionCheck::Both(u32::MAX, _, _)
    ));
    let singles =
        rules.map(|(id, t, s)| Matcher::builder().add_expression(id, t, s).build().unwrap());
    let inputs = [
        "cat rain owl fox",
        "red 青 ＢＬＵＥ cat snow",
        "BLUE red cat rain snow PINK",
        "b a one two a three fox dog",
        "three two one five a b",
        "cat cat",
        "",
    ];
    let docs: Vec<_> = inputs.into_iter().cycle().take(67).collect();
    for (doc, mut batch) in docs.iter().zip(m.batch_find_all(&docs)) {
        let mut want: Vec<_> = singles.iter().filter_map(|s| s.find(doc)).collect();
        let mut actual = m.find_all(doc);
        let key = |hit: &crate::Match| (hit.start, hit.end, hit.id);
        want.sort_by_key(key);
        actual.sort_by_key(key);
        batch.sort_by_key(key);
        assert_eq!(actual, want, "{doc}");
        assert_eq!(batch, want, "{doc}");
        assert_eq!(m.find(doc), want.first().copied(), "{doc}");
    }
}

#[test]
fn position_checks_distinguish_earliest_anchor_from_completion() {
    let m = crate::Matcher::builder()
        .add_expression(1, Transform::NONE, "x&b|abcdef~v")
        .add_expression(2, Transform::NONE, "c~q")
        .add_expression(3, Transform::NONE, "c~v")
        .add_expression(4, Transform::NONE, "b|abcdef&c~v")
        .build()
        .unwrap();
    let spans = |text| {
        let mut hits: Vec<_> = m
            .find_all(text)
            .into_iter()
            .map(|hit| (hit.id, hit.start, hit.end))
            .collect();
        hits.sort_unstable();
        hits
    };
    // b finishes first, but abcdef starts first. The winning anchor
    // must be kept whole only when it supplies the start of the proof.
    assert_eq!(
        spans("xabcdef"),
        [(1, 0, 3), (2, 3, 4), (3, 3, 4), (4, 1, 7)]
    );
    assert_eq!(spans("xabcdefv"), [(2, 3, 4)]);
}

#[test]
fn counted_ids_keep_overlaps_and_opposite_polarity_without_spans() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let c = Compiled::build(vec![
            rule(19, transform, "a|aa{3,}~deny"),
            rule(45, transform, "go&a|aa{0,2}"),
            rule(99, transform, "pin{3,}~cancel"),
            // Keep the ordinary occurrence path eligible for an early witness.
            rule(501, transform, "seen{3,}"),
            // Four positive terms keep the generic evaluator under test.
            rule(502, transform, "never&alpha&beta&gamma"),
        ])
        .unwrap();
        assert!(c.counted_index().is_none());
        let mut scratch = Scratch::default();
        for pad in [0, 62, 383, 4095, 8191] {
            for (tail, expected) in [
                ("seen seen seen", &[501][..]),
                ("a go", &[45][..]),
                ("aa go", &[19]),
                ("aa go deny", &[]),
                ("pin pin pin", &[99]),
                ("pin pin pin cancel", &[]),
            ] {
                let text = format!("{}{tail}", " ".repeat(pad));
                check_ids(&c, &text, expected);
                assert_eq!(c.any(&text, &mut scratch), expected.first().copied());
            }
        }
    }
}

#[test]
fn single_pipeline_counted_proofs_preserve_case_overlap_and_late_vetoes() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let c = Compiled::build(vec![
            rule(17, transform, "PIN{3,}~stop"),
            rule(103, transform, "a|aa{3,}~snow"),
            rule(207, transform, "go&PIN{0,2}"),
        ])
        .unwrap();
        assert!(c.counted_index().is_some());
        assert!(c.facts.masks.is_none());
        let mut scratch = Scratch::default();
        for padding in [0, 63, 255, 4095, 8193] {
            let prefix = " ".repeat(padding);
            let raw = transform == Transform::NONE;
            for (suffix, expected) in [
                ("PIN PIN PIN", &[17][..]),
                ("PIN PIN pin go", if raw { &[207] } else { &[17] }),
                ("PIN PIN ＰＩＮ go", if raw { &[207] } else { &[17] }),
                ("PIN PIN PIN STOP", if raw { &[17][..] } else { &[] }),
                ("aa PIN PIN PIN", &[17, 103]),
                ("aa go PIN PIN PIN stop snow", &[]),
            ] {
                let text = format!("{prefix}{suffix}");
                check_ids(&c, &text, expected);
                match c.any(&text, &mut scratch) {
                    Some(id) => assert!(expected.contains(&id)),
                    None => assert!(expected.is_empty()),
                }
            }
        }
    }
}

#[test]
fn single_veto_still_uses_its_deferred_check() {
    let c = Compiled::build(vec![rule(7, Transform::NONE, "x{3,}~stop")]).unwrap();
    assert!(c.counted_index().is_none());
}

#[test]
fn guarded_counts_merge_aliases_once_and_revisit_later_edges() {
    let c = Compiled::build(vec![
        rule(1, Transform::NORMALIZE, r"\bA|a\b{2}~deny"),
        rule(2, Transform::NORMALIZE, r"\ba\b{2,}~deny"),
        rule(3, Transform::NORMALIZE, r"go&\ba\b{0,1}"),
        rule(4, Transform::NORMALIZE, r"\bt|m\b{2}~deny"),
        rule(5, Transform::NORMALIZE, r"\ba|aa\b{2}~deny"),
    ])
    .unwrap();
    assert!(c.counted_index().is_some());
    for pad in [0, 4096] {
        for (text, expected) in [
            ("A", &[][..]),
            ("Ax xa", &[1]),
            ("A A A", &[2]),
            ("go xa a", &[1, 3]),
            ("go xa a a", &[2, 5]),
            ("go xa a a deny", &[]),
            ("™", &[4]),
            ("aa", &[1, 5]),
        ] {
            let text = format!("{}{text}", " ".repeat(pad));
            check_ids(&c, &text, expected);
            assert_eq!(
                c.any(&text, &mut Scratch::default()).is_some(),
                !expected.is_empty()
            );
        }
    }
}

#[test]
fn guarded_counts_keep_raw_and_normalized_neighbors_separate() {
    let c = Compiled::build(vec![
        rule(1, Transform::NONE, r"\b猫\b{3,}~烟"),
        rule(2, Transform::NORMALIZE, r"\b猫\b{3,}~烟"),
    ])
    .unwrap();
    assert!(c.counted_index().is_none());
    check_ids(&c, "™猫™ ™猫™ ™猫™", &[1]);
    check_ids(&c, "猫 猫 猫", &[1, 2]);
}

#[test]
fn long_counted_views_retire_only_after_all_subscribers_finish() {
    let mut specs = vec![
        rule(1, Transform::NONE, "a{2,}~stop"),
        rule(2, Transform::NONE, "a|b{5,}~deny"),
        rule(3, Transform::NONE, "go&a{0,6}"),
    ];
    for i in 0..70 {
        specs.push(RuleSpec {
            id: 100 + i,
            transform: Transform::NONE,
            kind: RuleKind::Expression,
            text: format!("x{i:03}~z{i:03}").into(),
        });
    }
    let c = Compiled::build(specs).unwrap();
    assert!(c.counted_index().is_some());
    for n in [0, 4096, 8192] {
        let text = format!("go aa {} x005 x069 x069", " ".repeat(n));
        check_ids(&c, &text, &[1, 3, 105, 169]);
        check_ids(&c, &format!("{text} bbb"), &[1, 2, 3, 105, 169]);
        check_ids(&c, &format!("{text} aaaaa z069"), &[1, 2, 105]);
        check_ids(&c, &format!("{text} aaaaa stop deny z005 z069"), &[]);
    }
}

#[test]
fn complete_id_queries_can_pack_rules_with_early_witnesses() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let c = Compiled::build(vec![
            rule(7, transform, "x{3,}"),
            rule(8, transform, "y~z"),
            rule(9, transform, "y&x{1,2}"),
        ])
        .unwrap();
        let (group, _) = c.counted_index().unwrap();
        assert!(group.early_witness);
        let mut scratch = Scratch::default();
        for (text, ids) in [
            ("yxxxz", &[7][..]),
            ("yx", &[8, 9]),
            ("xxxy", &[7, 8]),
            ("yxz", &[9]),
            ("yz", &[]),
        ] {
            check_ids(&c, text, ids);
            let witness = c.any(text, &mut scratch);
            assert_eq!(witness.is_some(), !ids.is_empty());
            if let Some(id) = witness {
                assert!(ids.contains(&id));
            }
        }
    }
}

#[test]
fn counted_id_output_includes_the_last_partial_block() {
    for size in [16, 17, 32, 33, 64, 65, 127, 128, 129] {
        let mut specs = vec![rule(1, Transform::NONE, "a{3,}")];
        for i in 2..=size {
            specs.push(RuleSpec {
                id: 3 * i,
                transform: Transform::NONE,
                kind: RuleKind::Expression,
                text: format!("x{i:03}~z{i:03}").into(),
            });
        }
        let c = Compiled::build(specs).unwrap();
        assert_eq!(c.counted_index().is_some(), size <= 128);
        check_ids(&c, &format!("aaa x{size:03}"), &[1, 3 * size]);
        check_ids(&c, &format!("aaa x{size:03} z{size:03}"), &[1]);
    }
}

#[test]
fn counted_edges_share_a_spelling_without_retiring_other_classes() {
    let c = Compiled::build(vec![
        rule(10, Transform::NONE, r"\bx{2,}~deny"),
        rule(20, Transform::NONE, r"x\b{2,}~deny"),
        rule(30, Transform::NONE, "x{3,}~deny"),
        rule(40, Transform::NONE, r"\bx\b{2,}~deny"),
    ])
    .unwrap();
    assert!(c.counted_index().is_some());
    for n in [3, 1400] {
        let head = "ax ".repeat(n);
        check_ids(&c, &head, &[20, 30]);
        check_ids(&c, &format!("{head}xa x"), &[10, 20, 30]);
        check_ids(&c, &format!("{head}xa x x"), &[10, 20, 30, 40]);
        check_ids(&c, &format!("{head}xa x x deny"), &[]);
    }
}

#[test]
fn guarded_rows_keep_direct_subscribers_outside_the_counter_budget() {
    for size in [65, 128, 129] {
        let mut rules = vec![rule(1, Transform::NONE, r"\ba\b{2,}~stop")];
        for i in 2..=size {
            rules.push(RuleSpec {
                id: i,
                transform: Transform::NONE,
                kind: RuleKind::Expression,
                text: format!(r"\bx{i:03}\b~deny{i:03}").into(),
            });
        }
        let c = Compiled::build(rules).unwrap();
        assert_eq!(c.counted_index().is_some(), size <= 128);
        check_ids(&c, &format!("a a x{size:03}"), &[1, size]);
        check_ids(&c, &format!("a xa x{size:03}y"), &[]);
        check_ids(&c, &format!("a a x{size:03} deny{size:03}"), &[1]);
    }
}

#[test]
fn guarded_row_ordinals_above_a_word_never_alias_lower_rows() {
    let specs = (1..=17)
        .map(|id| RuleSpec {
            id,
            transform: Transform::NONE,
            kind: RuleKind::Expression,
            text: format!(r"\bx{id:03}\b{{2}}~stop").into(),
        })
        .collect();
    let c = Compiled::build(specs).unwrap();
    assert!(c.counted_index().is_some());
    let mut text = " ".repeat(4096);
    for id in 1..=17 {
        text.push_str(&format!("x{id:03} x{id:03} "));
    }
    check_ids(&c, &text, &(1..=17).collect::<Vec<_>>());
    text.push_str(" x001");
    check_ids(&c, &text, &(2..=17).collect::<Vec<_>>());
}

#[test]
fn position_delivery_retires_only_after_all_subscribers_accept() {
    let c = Compiled::build(vec![
        rule(1, Transform::NONE, "cat{2,}~deny"),
        rule(2, Transform::NONE, r"\bcat\b{3,}~stop"),
        rule(3, Transform::NONE, "cat{4,}~gone"),
    ])
    .unwrap();
    let group = &c.groups[0];
    let mut scratch = Scratch::new();
    // The first two occurrences contribute only to unguarded counts.
    // The fifth completes the last guard. Further matches need no mapping.
    for tail in ["", " deny"] {
        let text = format!("scat cats cat cat cat {}{tail}", "cat ".repeat(64));
        let mut mapped = 0;
        scratch.ranges.clear();
        let result = group.independent_evidence(
            &text,
            false,
            scratch.position_hits(group, &text, false, false, |span| {
                mapped += 1;
                span
            }),
        );
        assert_eq!(result, ControlFlow::Continue(()));
        assert_eq!(mapped, 5 + usize::from(!tail.is_empty()));
        scratch.finish_positions();
        let mut hits = Vec::new();
        c.emit_positions(&scratch, |m| hits.push((m.id, m.start, m.end)));
        hits.sort_unstable();
        let mut expected = vec![(2, 10, 21), (3, 1, 17)];
        if tail.is_empty() {
            expected.insert(0, (1, 1, 8));
        }
        assert_eq!(hits, expected);
    }
}

#[test]
fn retiring_a_spelling_preserves_other_starts_and_edge_classes() {
    let c = Compiled::build(vec![
        rule(1, Transform::NONE, "a|baaaa{2,}~x"),
        rule(2, Transform::NONE, "dog~no"),
    ])
    .unwrap();
    let hit = c.find("baaaa").unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (1, 0, 5));

    let c = Compiled::build(vec![
        rule(1, Transform::NONE, r"\ba{2}~x"),
        rule(2, Transform::NONE, r"a\b{2,}~y"),
        rule(3, Transform::NONE, r"\ba\b~z"),
    ])
    .unwrap();
    let mut scratch = Scratch::new();
    let mut hits = Vec::new();
    for (text, first) in [("aX Xa a", true), ("aX Xa a a", false), ("aX Xa a", true)] {
        hits.clear();
        c.all_positions(text, &mut scratch, &mut hits);
        let mut spans: Vec<_> = hits.iter().map(|h| (h.id, h.start, h.end)).collect();
        spans.sort_unstable();
        let mut expected = vec![(2, 4, 7), (3, 6, 7)];
        if first {
            expected.insert(0, (1, 0, 7));
        }
        assert_eq!(spans, expected);
    }
}

#[test]
fn a_settled_alternative_cannot_complete_a_later_condition() {
    let c = Compiled::build(vec![rule(1, Transform::NONE, "a|b{2,}&z")]).unwrap();
    assert!(c.direct_proofs());
    for n in [6, 512, 8192] {
        let text = format!("aab{}z", ".".repeat(n));
        let hit = c.find(&text).unwrap();
        assert_eq!((hit.start, hit.end), (0, text.len()));
        let mut hits = Vec::new();
        c.all_positions(&text, &mut Scratch::new(), &mut hits);
        assert_eq!(hits, [hit]);
        assert!(c.find(&text[..text.len() - 1]).is_none());
    }
}
