use matcher_rs::{Matcher, Transform as T};

#[test]
fn independent_transform_semantics() {
    let n = T::NORMALIZE;
    let d = T::DIACRITIC;
    let r = T::ROMANIZE;
    let c = T::ROMANIZE_CHAR;
    let e = T::EMOJI_NORM;
    for (flags, rule, input, expected) in [
        (T::VARIANT_NORM, "么", "幺", true),
        (T::VARIANT_NORM, "麼", "么", true),
        (n, "Σ", "σ", true),
        (n, "十二", "102", false),
        (n, "山洞", "山0", false),
        (n, "北京", "北10000000000000000", false),
        (n, "が", "か", false),
        (n | d, "が", "か", false),
        (n, "cafe", "café", false),
        (n | d, "CAFÉ", "cafe", true),
        (d, "éx", "e\u{301}x", true),
        (n, "a", "а", false),
        (T::CONFUSABLE, "a", "а", true),
        (T::NUMBER, "12", "壹二", true),
        (T::NUMBER, "102", "十二", false),
        (n | c, "四海", "sihai", true),
        (T::NUMBER | c, "1", "一", true),
        (T::NUMBER | c, "yi", "一", false),
        (T::CONFUSABLE | T::NUMBER, "a1", "а一", true),
        (r, "西", "先", false),
        (r, "西安", "先", false),
        (c, "西安", "先", true),
        (r, "西安", "西安", true),
        (T::DELETE | e, "a🔥b", "a-🔥b", true),
        (T::DELETE | e, "ab", "a🔥b", false),
        (n | e, "trade_mark", "™", true),
    ] {
        let m = Matcher::builder().add_rule(1, flags, rule).build().unwrap();
        for padding in [0, 150] {
            let text = format!("{}{input}", "x".repeat(padding));
            assert_eq!(m.is_match(&text), expected, "{flags} {rule} {input}");
            assert_eq!(m.find_any(&text).is_some(), expected);
            assert_eq!(m.match_ids(&text).len(), usize::from(expected));
            assert_eq!(m.find(&text).is_some(), expected);
            assert_eq!(m.find_all(&text).len(), usize::from(expected));
        }
    }
}

#[test]
fn distinct_views_retain_source_offsets() {
    let m = Matcher::builder()
        .add_rule(1, T::DELETE | T::EMOJI_NORM, "a🔥b")
        .add_rule(2, T::DELETE, "ab")
        .add_rule(3, T::NORMALIZE | T::DIACRITIC, "cafe")
        .add_rule(4, T::NORMALIZE | T::CONFUSABLE | T::NUMBER, "a1")
        .build()
        .unwrap();
    for len in [0, 128] {
        let text = format!("{}a-🔥b CAFÉ а一", "x".repeat(len));
        let mut hits = m.find_all(&text);
        hits.sort_by_key(|h| h.id);
        assert_eq!(
            hits.iter()
                .map(|h| (h.id, &text[h.range()]))
                .collect::<Vec<_>>(),
            [(1, "a-🔥b"), (2, "a-🔥b"), (3, "CAFÉ"), (4, "а一")]
        );
    }
}
