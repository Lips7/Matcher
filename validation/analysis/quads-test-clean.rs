use crate::{Matcher, Transform};

const WORDS: [&str; 16] = [
    "able", "beta", "card", "drink", "east", "file", "goat", "hello", "item", "jack", "knot",
    "light", "milk", "none", "open", "paid",
];

#[test]
fn short_scans_defer_scratch_and_keep_exact_guards_overlaps_and_vetoes() {
    if crate::search::Quads::build(&WORDS, false).is_none() {
        return;
    }
    let mut scratch = crate::query::Scratch::new();
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    let mut ids = Vec::new();
    for (raw, folded) in [
        (Transform::NONE, Transform::NONE),
        (Transform::NORMALIZE, Transform::NORMALIZE),
        (Transform::NONE, Transform::NORMALIZE),
    ] {
        let mut builder = Matcher::builder()
            .add_expression(40, raw, r"\bwalk\b~stop")
            .add_expression(13, folded, "walk|walkway&ways")
            .add_expression(4, folded, "aaaa&aaaaa")
            .add_expression(0, raw, "walkway~stop")
            .add_expression(7, folded, r"\broad\b~halt");
        for (i, word) in WORDS.iter().enumerate() {
            builder = builder.add_expression(i as u32 + 100, folded, format!(r"\b{word}\b"));
        }
        let m = builder.build().unwrap();
        let c = &m.compiled;
        assert!(c.quad_group::<true>().is_some());
        assert!(c.quad_group::<false>().is_some());
        // A miss, a failed guard and a folded hit with no valid raw
        // spelling can all complete without borrowing proof storage.
        crate::query::SCRATCH.with_borrow_mut(|_| {
            for miss in ["?", "xroad", "xpaid", "xablex"] {
                assert_eq!(m.find(miss), None);
                assert!(m.find_all(miss).is_empty());
                assert!(m.match_ids(miss).is_empty());
            }
        });
        if raw != folded {
            assert_eq!(m.find("WALK"), None);
            assert_eq!(m.find("walk STOP").unwrap().id, 40);
            assert_eq!(m.find("walk stop"), None);
        }
        for head in [
            "walk",
            "walkway",
            "xroad road",
            "PAID",
            "aaaaa",
            "ｗalk",
            "猫road",
        ] {
            for tail in ["", " stop", " STOP", " ways", " halt", " paid"] {
                for len in [0usize, 31, 63, 64, 65, 126, 127, 128, 129] {
                    let text = format!(
                        "{}{}{}",
                        head,
                        "a".repeat(len.saturating_sub(head.len() + tail.len())),
                        tail
                    );
                    expected.clear();
                    c.all_positions(&text, &mut scratch, &mut expected);
                    expected.sort_unstable_by_key(|h| h.id);
                    let first = expected
                        .iter()
                        .min_by_key(|h| (h.start, h.end, h.id))
                        .copied();
                    assert_eq!(m.find(&text), first, "{text}");
                    m.find_all_into(&text, &mut actual);
                    actual.sort_unstable_by_key(|h| h.id);
                    assert_eq!(actual, expected, "{text}");
                    m.match_ids_into(&text, &mut ids);
                    ids.sort_unstable();
                    assert!(
                        ids.iter().copied().eq(expected.iter().map(|h| h.id)),
                        "{text}"
                    );
                }
            }
        }
    }
}

#[test]
fn retain_counted_queries_and_remapped_spellings_on_the_ordinary_path() {
    for rule in ["word{2,}", "WALK~stop"] {
        let mut builder = Matcher::builder().add_expression(0, Transform::NONE, rule);
        for (i, word) in WORDS.iter().enumerate() {
            builder =
                builder.add_expression(i as u32 + 1, Transform::NORMALIZE, format!(r"\b{word}\b"));
        }
        let m = builder.build().unwrap();
        assert!(m.compiled.quad_group::<true>().is_none());
        assert!(m.compiled.quad_group::<false>().is_none());
    }
}
