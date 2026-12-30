
#[test]
fn competing_literal_views_compare_original_endpoints_and_ids() {
    for packed in [false, true] {
        let mut builder = Matcher::builder()
            .add_literal(80, Transform::NONE, "b")
            .add_literal(70, Transform::NONE, "ß")
            .add_literal(60, Transform::NONE, "xy")
            .add_literal(50, Transform::NONE, "q")
            .add_literal(40, Transform::NORMALIZE, "abc")
            .add_literal(30, Transform::NORMALIZE, "ss")
            .add_literal(20, Transform::NORMALIZE, "ＳＳ")
            .add_literal(10, Transform::NORMALIZE, "s")
            .add_literal(90, Transform::NORMALIZE, "x")
            .add_literal(95, Transform::NORMALIZE, "Ｑ")
            .add_literal(15, Transform::NORMALIZE, "i")
            .add_literal(3, Transform::NORMALIZE, "ffix")
            .add_literal(5, Transform::NORMALIZE, "\u{307}");
        let words: Vec<_> = (0..128).map(|i| format!("unused{i}")).collect();
        if packed {
            for (i, word) in words.iter().enumerate() {
                builder = builder.add_literal(100 + i as u32, Transform::NONE, word);
            }
        }
        let m = builder.build().unwrap();
        assert_eq!(m.compiled.plain_rules().is_some(), packed);
        for (src, expected) in [
            ("", None),
            ("...", None),
            ("abＣ", Some((0, 5, 40))),
            ("ＡbＣ", Some((0, 7, 40))),
            ("xy", Some((0, 1, 90))),
            ("q", Some((0, 1, 50))),
            ("Q", Some((0, 1, 95))),
            ("ß", Some((0, 2, 10))),
            ("İ", Some((0, 2, 5))),
            ("ﬃx", Some((0, 3, 15))),
            ("ＳＳ", Some((0, 3, 10))),
        ] {
            let triple = |h: crate::Match| (h.start, h.end, h.id);
            assert_eq!(m.find(src).map(triple), expected);
            for n in [1, 62, 63, 127, 510, 4095] {
                let text = format!("{}{src}{}", ".".repeat(n), ".".repeat(160));
                let want = expected.map(|(start, end, id)| (start + n, end + n, id));
                assert_eq!(m.find(&text).map(triple), want);
                assert_eq!(m.batch_find(&[&text])[0].map(triple), want);
            }
        }
    }
}

#[test]
fn a_normalized_prefix_must_resolve_an_earlier_start_across_the_cut() {
    let m = Matcher::builder()
        .add_literal(1, Transform::NORMALIZE, "b")
        .add_expression(2, Transform::NORMALIZE, "abc|猫")
        .build()
        .unwrap();
    for n in [62, 63, 510, 511] {
        let text = format!("{}abＣ{}", ".".repeat(n), ".".repeat(200));
        let hit = m.find(&text).unwrap();
        assert_eq!((hit.start, hit.end, hit.id), (n, n + 5, 2));
    }
}
