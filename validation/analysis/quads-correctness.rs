#[test]
fn private_quads_repeated_single_batch_and_fallback_match_position_bypass() {
    use crate::{Matcher, Transform};

    let mut builder = Matcher::builder()
        .add_expression(40, Transform::NONE, r"\bwalk\b~stop")
        .add_expression(13, Transform::NORMALIZE, "walk|walkway&ways")
        .add_expression(4, Transform::NORMALIZE, "aaaa&aaaaa")
        .add_expression(0, Transform::NONE, "walkway~stop")
        .add_expression(7, Transform::NORMALIZE, r"\broad\b~halt");
    for (i, word) in [
        "able", "beta", "card", "drink", "east", "file", "goat", "hello",
        "item", "jack", "knot", "light", "milk", "none", "open", "paid",
    ].iter().enumerate() {
        builder = builder.add_expression(i as u32 + 100, Transform::NORMALIZE, format!(r"\b{word}\b"));
    }
    let matcher = builder.build().unwrap();
    let quad_enabled = matcher.compiled.quad_group::<true>().is_some();
    assert_eq!(quad_enabled, matcher.compiled.quad_group::<false>().is_some());

    fn bypass(m: &crate::Matcher, text: &str) -> (Option<crate::Match>, Vec<crate::Match>, Vec<crate::RuleId>) {
        let mut scratch = crate::query::Scratch::new();
        let mut all = Vec::new();
        m.compiled.all_positions(text, &mut scratch, &mut all);
        all.sort_unstable_by_key(|hit| hit.id);
        let first = all.iter().min_by_key(|hit| (hit.start, hit.end, hit.id)).copied();
        let ids = all.iter().map(|hit| hit.id).collect();
        (first, all, ids)
    }

    // Repeated single calls and mixed batch calls all run on this same test
    // thread, reusing the prototype's thread-local scratch between queries.
    let eligible = [
        "walkway ways walk stop",
        "road xroad aaaa aaaaa paid",
        "xroad road PAID",
        "walk STOP",
        "walk stop",
        "aaaaa",
        "nothing matches here",
    ];
    let long = format!("walk {} road", "a".repeat(180));
    let non_ascii = "walk café road";
    for round in 0..24 {
        for text in eligible.iter().copied().chain([long.as_str(), non_ascii]) {
            let (first, all, ids) = bypass(&matcher, text);
            assert_eq!(matcher.find(text), first, "round {round}: {text:?}");
            let mut actual = matcher.find_all(text);
            actual.sort_unstable_by_key(|hit| hit.id);
            assert_eq!(actual, all, "round {round}: {text:?}");
            let mut actual_ids = matcher.match_ids(text);
            actual_ids.sort_unstable();
            assert_eq!(actual_ids, ids, "round {round}: {text:?}");
            assert_eq!(matcher.is_match(text), !ids.is_empty(), "round {round}: {text:?}");
        }

        let rows = [eligible[round % eligible.len()], long.as_str(), eligible[(round + 3) % eligible.len()], non_ascii];
        let expected: Vec<_> = rows.iter().map(|text| bypass(&matcher, text)).collect();
        assert_eq!(matcher.batch_find(&rows), expected.iter().map(|x| x.0).collect::<Vec<_>>());
        let mut actual_all = matcher.batch_find_all(&rows);
        for row in &mut actual_all { row.sort_unstable_by_key(|hit| hit.id); }
        assert_eq!(actual_all, expected.iter().map(|x| x.1.clone()).collect::<Vec<_>>());
        let mut actual_ids = matcher.batch_match_ids(&rows);
        for row in &mut actual_ids { row.sort_unstable(); }
        assert_eq!(actual_ids, expected.iter().map(|x| x.2.clone()).collect::<Vec<_>>());
        assert_eq!(matcher.batch_is_match(&rows), expected.iter().map(|x| !x.2.is_empty()).collect::<Vec<_>>());
    }

    // Eligible evidence-free calls complete while the same thread already
    // holds the scratch cell. A call that finds an approved posting then
    // follows the ordinary non-nested ownership contract.
    if quad_enabled {
        crate::query::SCRATCH.with_borrow_mut(|_| {
            for text in ["?", "xroad", "xpaid", "xablex"] {
                assert_eq!(matcher.find(text), None);
                assert!(matcher.find_all(text).is_empty());
                assert!(matcher.match_ids(text).is_empty());
            }
        });
    }

    // Counted dictionaries do not select Quads and retain normal behavior.
    let counted = Matcher::builder()
        .add_expression(9, Transform::NORMALIZE, "word{2,}")
        .add_expression(10, Transform::NORMALIZE, r"\bword\b")
        .build().unwrap();
    assert!(counted.compiled.quad_group::<true>().is_none());
    assert!(counted.compiled.quad_group::<false>().is_none());
    let long_text = "x".repeat(180);
    for text in ["word", "word word", "word word word", long_text.as_str()] {
        let (first, all, ids) = bypass(&counted, text);
        assert_eq!(counted.find(text), first);
        let mut actual = counted.find_all(text); actual.sort_unstable_by_key(|hit| hit.id);
        assert_eq!(actual, all);
        let mut actual_ids = counted.match_ids(text); actual_ids.sort_unstable();
        assert_eq!(actual_ids, ids);
    }
}
