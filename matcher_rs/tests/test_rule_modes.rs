use matcher_rs::{Matcher, MatcherError, RuleError, Transform as T};

#[test]
fn literal_metadata_round_trips_without_parsing_operators() {
    let terms = ["AT&T", "a|b", "~bad", r"\bcat\b", "|=escaped", "a\\b", "x"];
    let m = terms
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, s)| {
            b.add_literal(i as u32, T::NONE, *s)
        })
        .build()
        .unwrap();
    assert!(!m.is_match("T..AT cat bad"));
    assert_eq!(m.rule(0).unwrap().text, "AT&T");
    assert_eq!(m.rule(6).unwrap().text, "x");
    let copy = (0..terms.len() as u32)
        .map(|id| m.rule(id).unwrap())
        .fold(Matcher::builder(), |b, r| {
            b.add_literal(r.id, r.transform, r.text)
        })
        .build()
        .unwrap();
    for (i, word) in terms.iter().enumerate() {
        assert!(m.match_ids(word).contains(&(i as u32)));
        assert_eq!(copy.find(word), m.find(word));
    }
    #[cfg(feature = "serde")]
    {
        let restored: Matcher = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        for id in 0..terms.len() as u32 {
            assert_eq!(m.rule(id), restored.rule(id));
        }
        assert_eq!(m.batch_find(&terms), restored.batch_find(&terms));
    }
}

#[test]
fn literal_views_keep_offsets_and_validation() {
    let m = Matcher::builder()
        .add_literal(1, T::DELETE | T::NORMALIZE, "AT&T")
        .add_expression(2, T::NONE, "AT&T")
        .build()
        .unwrap();
    assert_eq!(m.match_ids("T..AT"), [2]);
    assert_eq!(m.find("猫ＡＴ&Ｔ").unwrap().range(), 3..13);
    assert!(!m.is_match("att"));
    for s in ["", "|="] {
        assert!(matches!(
            Matcher::builder().add_expression(1, T::NONE, s).build(),
            Err(MatcherError::InvalidRule {
                reason: RuleError::EmptyAlternative,
                ..
            })
        ));
    }
    assert!(
        Matcher::builder()
            .add_literal(1, T::NONE, "")
            .build()
            .is_err()
    );
    assert!(
        Matcher::builder()
            .add_literal(1, T::DIACRITIC, "\u{301}")
            .build()
            .is_err()
    );
}

#[test]
fn mixed_rules_match_independent_evaluators() {
    // The same spelling has multiple subscribers, including a lower-ID
    // conditional rule that can invalidate an otherwise plausible first hit.
    let rules = [
        (0, r"\bcat\b"),
        (1, "alpha~reject"),
        (2, "beta{2,}"),
        (3, "prefix&end"),
        (4, "cat"),
        (5, "alpha"),
        (6, "beta|other"),
        (7, "end"),
        (8, "fix"),
        (9, "hello"),
        (10, "abc"),
        (11, "ab"),
        (12, "spare"),
        (13, "AT&T"),
        (14, "aaa{2,}"),
        (15, r"\btest|test\b"),
        (16, "xword"),
        (17, "ffi"),
        (18, "longer"),
        (19, "needle"),
    ];
    for flags in [T::NONE, T::NORMALIZE] {
        let m = rules
            .iter()
            .fold(Matcher::builder(), |b, &(id, s)| {
                b.add_expression(id, flags, s)
            })
            .build()
            .unwrap();
        let singles = rules.map(|(id, s)| {
            Matcher::builder()
                .add_expression(id, flags, s)
                .build()
                .unwrap()
        });
        let docs = [
            "cat",
            "cats",
            "🔥cat",
            "xcat! test",
            "alpha",
            "alpha reject",
            "beta",
            "beta beta",
            "prefix end",
            "aaaa",
            "AT&T",
            "abc",
            "needle",
            "ﬃ",
            "HELLO CAT",
            "no match",
        ];
        for s in docs {
            for text in [
                s.to_owned(),
                format!("{} {s} {}", " ".repeat(8190), "hello ".repeat(900)),
                format!("needle {} {s} reject", " ".repeat(16384)),
            ] {
                let mut expected: Vec<_> =
                    singles.iter().filter_map(|one| one.find(&text)).collect();
                expected.sort_by_key(|h| h.id);
                let first = expected
                    .iter()
                    .min_by_key(|h| (h.start, h.end, h.id))
                    .copied();
                assert_eq!(m.find(&text), first, "{flags} {s}");
                assert_eq!(m.is_match(&text), first.is_some());
                assert_eq!(m.find_any(&text).is_some(), first.is_some());
                if let Some(id) = m.find_any(&text) {
                    assert!(expected.iter().any(|h| h.id == id));
                }
                let mut hits = m.find_all(&text);
                hits.sort_by_key(|h| h.id);
                assert_eq!(hits, expected);
                let mut ids = vec![u32::MAX];
                m.match_ids_into(&text, &mut ids);
                ids[1..].sort_unstable();
                assert_eq!(ids[0], u32::MAX);
                assert_eq!(ids[1..], expected.iter().map(|h| h.id).collect::<Vec<_>>());
            }
        }
    }
}

#[test]
fn long_block_hits_and_late_conditions_preserve_all_batch_rows() {
    for flags in [T::NONE, T::NORMALIZE] {
        let base = || {
            (0..1024).fold(Matcher::builder(), |b, i| {
                b.add_literal(i, flags, format!("key{i:04}"))
            })
        };
        let m = base()
            .add_expression(1100, flags, r"\bguard\b")
            .add_expression(1101, flags, "start&end~veto")
            .add_expression(1102, flags, "key0001|alias")
            .add_expression(1103, flags, "twice{2,}")
            .build()
            .unwrap();
        let pure = base().build().unwrap();
        let prefix = format!("key0001 {}key0002", " ".repeat(8181));
        for (model, expected) in [(&pure, vec![1, 2]), (&m, vec![1, 2, 1102])] {
            assert_eq!(model.find(&prefix).unwrap().id, 1);
            let mut ids = model.match_ids(&prefix);
            ids.sort_unstable();
            assert_eq!(ids, expected);
        }
        let mixed = format!("start {prefix} guard twice twice end");
        let veto = format!("{mixed} veto");
        let rejected = format!("{prefix} xguard twice");
        let docs = [veto.as_str(), &mixed, &prefix, &rejected, ""];
        let mut ids = vec![42];
        let mut offsets = vec![99];
        m.batch_match_ids_into(&docs, &mut ids, &mut offsets);
        for (i, expected) in [
            vec![1, 2, 1100, 1102, 1103],
            vec![1, 2, 1100, 1101, 1102, 1103],
            vec![1, 2, 1102],
            vec![1, 2, 1102],
            vec![],
        ]
        .iter()
        .enumerate()
        {
            let row = &mut ids[offsets[i]..offsets[i + 1]];
            row.sort_unstable();
            assert_eq!(row, expected);
        }
        assert_eq!(m.find(&mixed).unwrap().id, 1101);
        assert_eq!(m.find(&veto).unwrap().id, 1);
    }
}
