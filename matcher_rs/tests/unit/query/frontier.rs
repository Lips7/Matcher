use crate::{
    Match, RuleKind, Transform,
    compiler::{GeneralRules, RuleSpec},
    query::Scratch,
};

fn compile(words: &[(Transform, &str)]) -> GeneralRules {
    let specs = words
        .iter()
        .enumerate()
        .map(|(id, &(transform, word))| RuleSpec {
            id: id as u32,
            kind: RuleKind::Expression,
            transform,
            text: word.into(),
        })
        .collect();
    GeneralRules::fixture(specs)
}

fn check(compiled: &GeneralRules, text: &str, expected_probe: bool) -> Option<Match> {
    assert!(compiled.starts.is_some());
    let mut all = Vec::new();
    compiled.append_find_all(text, &mut all);
    let first = all.into_iter().min_by_key(|m| (m.start, m.end, m.id));
    assert_eq!(compiled.find(text), first);
    let probe = compiled.check_starts(text, &mut Scratch::new());
    assert_eq!(probe.is_some(), expected_probe);
    if probe.is_some() {
        assert_eq!(probe, first);
    }
    first
}

#[test]
fn earliest_positive_may_need_a_late_check_or_an_overlap() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    let c = compile(&[
        (raw, r"\bcat\b~veto"),
        (norm, "f{2,}"),
        (norm, "tail&second"),
        (raw, "aaa{2,}"),
        (raw, "x~other"),
        (norm, r"\bguard\b"),
        (raw, "veto&ok"),
        (raw, "red|long~never"),
    ]);
    let pad = ".".repeat(4096);
    for (head, tail, id, start, end) in [
        ("cat ﬃ", "veto", 1, 4, 7),
        ("cat ﬃ", "other", 0, 0, 3),
        ("aaaa", "", 3, 0, 4),
        ("ﬃ", "", 1, 0, 3),
        ("tail cat", "SECOND", 2, 0, 4110),
        ("second cat", "Tail", 2, 0, 4110),
        ("x guard", "other", 5, 2, 7),
        ("veto cat", "ok", 6, 0, 4106),
        ("reddish cat", "", 7, 0, 3),
    ] {
        let text = format!("{head}{pad}{tail}");
        assert_eq!(check(&c, &text, true), Some(Match { id, start, end }));
    }
}

#[test]
fn competing_starts_preserve_ties_and_unknown_owners() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    let pad = ".".repeat(4096);
    let c = compile(&[
        (raw, r"\bCat\b~done"),
        (norm, r"\bcat\b"),
        (raw, "Cat&z"),
        (norm, "cat&after"),
        (raw, "miss&shared"),
        (raw, "late&shared"),
        (norm, r"\bß\b"),
        (norm, "s{2,}"),
        (raw, "xx{2}"),
    ]);
    for (head, tail, certain, winner) in [
        ("Cat", "after z", true, 0),
        ("Cat", "after z done", true, 1),
        ("CAT", "z", true, 1),
        ("ß", "", true, 6),
        ("shared CAT", "late", false, 5),
        ("xxx CAT", "", false, 8),
        ("xxxx CAT", "", false, 1),
    ] {
        let text = format!("{head}{pad}{tail}");
        assert_eq!(check(&c, &text, certain).unwrap().id, winner);
    }
    let mut words = vec![(raw, r"\bcat\b"), (norm, r"\bcat\b")];
    words.extend([(raw, "cat|aa~no"), (raw, "cat|bb~no"), (raw, "cat|cc~no")]);
    let c = compile(&words);
    assert_eq!(check(&c, &format!("cat{pad}"), false).unwrap().id, 0);
}

#[test]
fn late_longer_matches_and_projection_cuts_do_not_escape() {
    let c = compile(&[
        (Transform::NONE, r"\bcde\b"),
        (Transform::NORMALIZE, r"\bguard\b"),
        (Transform::NONE, "b~no"),
        (Transform::NONE, "c~no"),
        (Transform::NONE, "d~no"),
        (Transform::NONE, "e~no"),
        (Transform::NONE, "f~no"),
        (Transform::NONE, "abcdefghij&tail"),
        (Transform::NORMALIZE, "株|会社&far"),
    ]);
    let pad = ".".repeat(4096);
    let hit = check(&c, &format!("abcdefghij{pad}tail"), true).unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (7, 0, 4110));
    for i in 96..139 {
        let text = format!("{}㍿ guard{pad}far", ".".repeat(i));
        let reference = Match {
            id: 8,
            start: i,
            end: text.len(),
        };
        assert_eq!(c.find(&text), Some(reference));
    }
}

#[test]
fn expansion_ties_keep_both_views_and_the_first_alternative_end() {
    let c = compile(&[
        (Transform::NONE, "ß~end"),
        (Transform::NORMALIZE, r"\bs\b"),
        (Transform::NORMALIZE, "s{2,}"),
        (Transform::NONE, "abcdef|b&de"),
        (Transform::NONE, r"\bother\b"),
    ]);
    let pad = ".".repeat(4096);
    for (suffix, id) in [("END", 0), ("end", 2)] {
        let text = format!("ß{pad}{suffix}");
        assert_eq!(
            check(&c, &text, true),
            Some(Match {
                id,
                start: 0,
                end: 2
            })
        );
    }
    let text = format!("abcdef{pad}");
    assert_eq!(
        check(&c, &text, true),
        Some(Match {
            id: 3,
            start: 0,
            end: 6
        })
    );
}

#[test]
fn ignored_ascii_edits_keep_repeated_term_offsets_at_a_changed_tail() {
    let c = compile(&[
        (Transform::NONE, r"\b明日\b"),
        (Transform::NORMALIZE, "見学{2,}"),
    ]);
    let group = c.joint_fold().unwrap();
    assert!(group.normalization_check.is_some());
    let pad = ".".repeat(4096);
    for head in ["™見学，", "見学™", "⾒学™"] {
        for tail in ["⾒学", "見学"] {
            let text = format!("{head}{pad}{tail}");
            let start = if head.starts_with('™') { 3 } else { 0 };
            assert_eq!(
                check(&c, &text, true),
                Some(Match {
                    id: 1,
                    start,
                    end: text.len()
                })
            );
        }
    }
    let rejected = compile(&[
        (Transform::NONE, r"\bcat\b{3,}"),
        (Transform::NORMALIZE, r"\bdog\b{3,}"),
    ]);
    assert!(rejected.starts.is_none());
}

#[test]
fn original_and_folded_compete_before_and_across_the_cut() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    let c = compile(&[(norm, "cat~stop"), (raw, "cat~stop"), (raw, "stop")]);
    let pad = ".".repeat(1536);
    for (tail, winner, fast) in [("STOP", 1, true), ("", 0, true), ("stop", 2, false)] {
        let text = format!("cat{pad}{tail}");
        assert_eq!(check(&c, &text, fast).unwrap().id, winner);
    }
    let key = format!("{}cat{}", "a".repeat(20), "b".repeat(41));
    let rule = format!("{key}&tail");
    let c = compile(&[(raw, "cat~stop"), (norm, &rule)]);
    let text = format!("{}{key}{pad}tail", ".".repeat(75));
    let hit = check(&c, &text, false).unwrap();
    assert_eq!((hit.start, hit.end, hit.id), (75, text.len(), 1));
}

#[test]
fn completed_and_partial_evidence_use_their_own_source_coordinates() {
    for t in [Transform::NONE, Transform::NORMALIZE] {
        let c = compile(&[(t, r"\bcat\b~end"), (t, "end&tail"), (t, "pivot{2,}")]);
        for len in [1023, 1024, 1025] {
            let text = format!("cat{}end{}tail", ".".repeat(123), ".".repeat(len - 133));
            assert_eq!(text.len(), len);
            let mut all = vec![];
            c.append_find_all(&text, &mut all);
            assert_eq!(
                c.find(&text),
                all.into_iter().min_by_key(|m| (m.start, m.end, m.id))
            );
        }
    }
    let c = compile(&[
        (Transform::NORMALIZE, "見学{2,}"),
        (Transform::NORMALIZE, "明日~今日"),
    ]);
    let text = format!("™見学{}⾒学", ".".repeat(1440));
    assert_eq!(
        check(&c, &text, true),
        Some(Match {
            id: 0,
            start: 3,
            end: text.len()
        })
    );
}

#[test]
fn simple_identity_queries_keep_existing_shortcuts() {
    let raw = Transform::NONE;
    for c in [
        compile(&[(raw, "x{2,}")]),
        compile(&[(raw, "x"), (raw, "y"), (raw, "z&k")]),
    ] {
        assert!(c.starts.is_none());
        assert_eq!(c.find(&"x".repeat(2048)).unwrap().id, 0);
    }
}

#[test]
fn only_non_erasing_normalization_can_supply_secondary_proofs() {
    let c = compile(&[
        (Transform::NONE, r"\bcat\b"),
        (Transform::DIACRITIC, r"\bcafe\b"),
    ]);
    assert!(c.joint_fold().is_some());
    assert!(c.starts.is_none());
    let text = format!("café{}cat", ".".repeat(1500));
    assert_eq!(c.find(&text).unwrap().id, 1);
}

#[test]
fn a_late_spelling_can_change_the_earliest_proof() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    let compiled = compile(&[
        (raw, r"\bCat\b~z"),
        (norm, r"\bb\b"),
        (norm, "c{2,}"),
        (raw, "d&e"),
        (norm, "x|y&t&u~v"),
        (raw, "ß~end"),
        (norm, "s{2,}"),
        (raw, "o{2}"),
        (raw, "e&z"),
        (norm, "ab|a&k"),
    ]);
    assert!(!compiled.facts.pending.is_empty());
    let group = compiled.combined_index().unwrap();
    assert!(group.normalized.is_none());
    for n in [7, 64, 384, 900] {
        let pad = ".".repeat(n);
        for (head, tail, winner) in [
            ("Cat b", "Z", 0),
            ("Cat b", "z", 1),
            ("CAT b", "", 1),
            ("C b", "c", 2),
            ("d b", "e", 3),
            ("e b", "z", 8),
            ("x b", "u T", 4),
            ("y b", "t u V", 1),
            ("ß b", "END", 5),
            ("ß b", "end", 6),
            ("oo b", "", 7),
            ("oo b", "o", 1),
            ("ab b", "k", 9),
        ] {
            let text = format!("{head}{pad}{tail}");
            let mut all = Vec::new();
            compiled.append_find_all(&text, &mut all);
            let expected = all.into_iter().min_by_key(|m| (m.start, m.end, m.id));
            assert_eq!(expected.unwrap().id, winner, "{text}");
            assert_eq!(compiled.find(&text), expected, "{text}");
        }
    }
}

#[test]
fn spelling_collisions_and_shared_positive_facts_keep_all_late_conditions() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    let mut words = vec![
        (raw, r"\bstart\b~z"),
        (raw, r"\bstart\b&last"),
        (norm, r"\bb\b"),
        (norm, "ee{2,}"),
    ];
    let filler: Vec<_> = (0..130).map(|i| format!("w{i:03}")).collect();
    words.extend(filler.iter().map(|word| (norm, word.as_str())));
    let compiled = compile(&words);
    let group = compiled.joint_fold().unwrap();
    assert!(!compiled.facts.pending.is_empty());
    assert!(group.targets.len() > 2 * 63);
    let pad = filler.join(" ");
    for (head, tail, winner) in [
        ("start b", "last z", 1),
        ("start b", "z", 2),
        ("start b", "", 0),
        ("ee b", "ee", 3),
        ("eee", "", 3),
    ] {
        let text = format!("{head} {pad} {tail}");
        assert!(text.len() < super::MIN_INPUT);
        // Finding an early winner can discard later, unrelated evidence.
        // The next complete query must still see every filler rule.
        let first = compiled.find(&text);
        let mut all = Vec::new();
        compiled.append_find_all(&text, &mut all);
        let mut ids = Vec::new();
        compiled.append_match_ids(&text, &mut ids);
        for id in 4..words.len() as u32 {
            assert!(ids.contains(&id));
            assert!(all.iter().any(|hit| hit.id == id));
        }
        let expected = all.into_iter().min_by_key(|m| (m.start, m.end, m.id));
        assert_eq!(expected.unwrap().id, winner, "{head} / {tail}");
        assert_eq!(first, expected);
        assert_eq!(compiled.find(&text), expected);
    }
}

#[test]
fn only_competitive_starts_extend_the_watch() {
    use crate::compiler::SUFFICIENT;
    let mut watch = super::Watch {
        dependencies: &[SUFFICIENT, 1, 2, 4],
        needed: 0,
        upper: usize::MAX,
    };
    watch.observe(0, 3, true);
    watch.observe(1, 4, false);
    watch.observe(2, 3, false);
    watch.observe(3, 1, false);
    assert_eq!(watch.needed & !SUFFICIENT, 6);
}

#[test]
fn a_later_report_can_still_anchor_an_earlier_rule() {
    use Transform as T;
    let counted = compile(&[
        (T::NONE, "abcde&d{2,}~stop"),
        (T::NORMALIZE, "b"),
        (T::NORMALIZE, "b~late"),
        (T::NONE, "d&tail"),
    ]);
    let tied = compile(&[
        (T::NORMALIZE, "\u{307}~stop"),
        (T::NORMALIZE, "i"),
        (T::NONE, "X~z"),
    ]);
    for (compiled, start, tail) in [(&counted, "abcde", "d"), (&tied, "İ", "")] {
        assert!(!compiled.facts.pending.is_empty());
        for n in [8, 128, 900] {
            for (veto, id) in [("", 0), (" stop", 1)] {
                let text = format!("{start}{}{tail}{veto}", ".".repeat(n));
                let mut all = Vec::new();
                compiled.append_find_all(&text, &mut all);
                let expected = all.into_iter().min_by_key(|m| (m.start, m.end, m.id));
                assert_eq!(expected.unwrap().id, id);
                assert_eq!(compiled.find(&text), expected);
            }
        }
    }
}
