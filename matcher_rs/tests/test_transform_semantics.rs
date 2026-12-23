use matcher_rs::{Matcher, Transform as T};

#[test]
fn independent_transform_semantics() {
    let n = T::NORMALIZE;
    let d = T::DIACRITIC;
    let r = T::ROMANIZE;
    let c = T::ROMANIZE_COMPACT;
    let e = T::EMOJI;
    for (flags, rule, input, expected) in [
        (T::VARIANT, "么", "幺", true),
        (T::VARIANT, "麼", "么", true),
        (n, "Σ", "σ", true),
        (n, "1", "一", false),
        (n | T::DIGIT, "1", "一", true),
        (n | T::DIGIT, "iv", "Ⅳ", true),
        (n | T::DIGIT, "4", "Ⅳ", false),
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
        (T::DIGIT, "12", "壹二", true),
        (T::DIGIT, "102", "十二", false),
        (n | c, "四海", "sihai", true),
        (T::DIGIT | c, "1", "一", true),
        (T::DIGIT | c, "yi", "一", false),
        (T::CONFUSABLE | T::DIGIT, "a1", "а一", true),
        (r, "西", "先", false),
        (r, "西安", "先", false),
        (c, "西安", "先", true),
        (r, "西安", "西安", true),
        (T::DELETE | e, "a🔥b", "a-🔥b", true),
        (T::DELETE | e, "ab", "a🔥b", false),
        (n | e, "trade_mark", "™", true),
    ] {
        let m = Matcher::builder()
            .add_expression(1, flags, rule)
            .build()
            .unwrap();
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
        .add_expression(1, T::DELETE | T::EMOJI, "a🔥b")
        .add_expression(2, T::DELETE, "ab")
        .add_expression(3, T::NORMALIZE | T::DIACRITIC, "cafe")
        .add_expression(4, T::NORMALIZE | T::CONFUSABLE | T::DIGIT, "a1")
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

#[test]
fn generated_tokens_preserve_separators_and_source_ranges() {
    for (flags, rule, text, hit) in [
        (T::ROMANIZE, "zhong guo", "中国", Some("中国")),
        (T::ROMANIZE, "中国", "zhong guo", Some("zhong guo")),
        (T::ROMANIZE, "zhong  guo", "中国", None),
        (T::ROMANIZE, "zhong  guo", "中  国", Some("中  国")),
        (T::ROMANIZE, "西", "xian", None),
        (T::ROMANIZE, " 西 ", "xi", None),
        (T::EMOJI, "🔥", "bonfire", None),
        (T::EMOJI, "🔥", "fire", Some("fire")),
        (T::EMOJI, "fireq", "🔥q", None),
        (T::EMOJI, "fire q", "🔥q", Some("🔥q")),
        (T::EMOJI, "fire q", "🔥\u{fe0f} q", Some("🔥\u{fe0f} q")),
        (T::EMOJI, "🔥q", "fire q", Some("fire q")),
        (
            T::ROMANIZE | T::EMOJI,
            "zhong fire guo",
            "中🔥国",
            Some("中🔥国"),
        ),
    ] {
        let m = Matcher::builder()
            .add_literal(42, flags, rule)
            .build()
            .unwrap();
        for padding in [0, 63, 4095, 16384] {
            let input = format!("{}{text}", ".".repeat(padding));
            let expected = hit.map(|s| matcher_rs::Match {
                id: 42,
                start: padding,
                end: padding + s.len(),
            });
            assert_eq!(
                m.find(&input),
                expected,
                "{rule} on {text}, offset {padding}"
            );
            assert_eq!(m.find_all(&input), expected.as_slice());
            assert_eq!(m.is_match(&input), expected.is_some());
            assert_eq!(m.find_any(&input), expected.map(|m| m.id));
            assert_eq!(m.match_ids(&input), expected.map(|m| m.id).as_slice());
        }
    }
}

#[test]
fn only_internal_separators_and_explicit_spaces_are_searchable() {
    let both = T::ROMANIZE | T::EMOJI;
    let matcher = Matcher::builder()
        .add_literal(1, both, " ")
        .add_expression(2, both, " {2}")
        .add_literal(3, both, " fire ")
        .add_literal(4, both, " 西 ")
        .build()
        .unwrap();
    for (text, expected) in [
        ("中", &[][..]),
        ("🔥", &[]),
        ("西", &[]),
        ("🔥\u{fe0f}", &[]),
        ("🔥中", &[1]),
        ("西\u{fe0f}安", &[1]),
        ("西\u{200d}  安", &[1, 2]),
        (" 🔥 ", &[1, 2, 3]),
        (" 西 ", &[1, 2, 4]),
    ] {
        let mut ids = matcher.match_ids(text);
        ids.sort_unstable();
        assert_eq!(ids, expected, "{text:?}");
        assert_eq!(matcher.find_all(text).len(), expected.len());
        assert_eq!(matcher.find(text).is_some(), !expected.is_empty());
    }
}

#[test]
fn emoji_modifiers_do_not_split_syllables_or_lose_guards() {
    let both = T::ROMANIZE | T::EMOJI;
    let m = Matcher::builder()
        .add_literal(1, both, "西安")
        .add_literal(2, both, "西\u{fe0f}")
        .add_literal(3, both, "xi  an")
        .add_literal(4, T::ROMANIZE, "xi an")
        .add_literal(5, T::ROMANIZE | T::VARIANT, "xi an")
        .build()
        .unwrap();
    assert_eq!(m.match_ids("xi"), [2]);
    assert!(!m.is_match("xian"));
    assert_eq!(m.find("西  安").unwrap().id, 2);
    assert!(m.match_ids("西  安").contains(&3));
    for prefix in ["".to_owned(), ".".repeat(256)] {
        for input in ["西\u{200d}安", "西\u{fe0f}安", "西\u{200d}\u{fe0f}安"] {
            let text = format!("{prefix}{input}");
            let mut hits = m.find_all(&text);
            hits.sort_by_key(|h| h.id);
            assert_eq!(hits.len(), 2);
            assert_eq!((hits[0].id, &text[hits[0].range()]), (1, input));
            assert_eq!((hits[1].id, &text[hits[1].range()]), (2, "西"));
            assert_eq!(m.find(&text), Some(hits[1]));
            assert_eq!(m.batch_find(&[&text]), [Some(hits[1])]);
        }
    }
}

#[test]
fn composed_transforms_normalize_generated_text_and_preserve_ranges() {
    for (flags, forms) in [
        (T::NORMALIZE | T::VARIANT, &["車", "車", "车", "⾞"][..]),
        (T::NORMALIZE | T::VARIANT, &["㈾", "(資)", "(资)"]),
        (T::EMOJI | T::DIACRITIC, &["🪅", "piñata", "pinata"]),
        (
            T::ROMANIZE | T::DIACRITIC,
            &["西安", "西\u{301}安", "xi an"],
        ),
        (
            T::EMOJI | T::DIACRITIC,
            &["🔥🔥", "🔥\u{301}🔥", "fire fire"],
        ),
        (
            T::EMOJI | T::ROMANIZE | T::DIACRITIC,
            &["西🪅", "西\u{301}\u{fe0f}🪅", "xi pinata"],
        ),
    ] {
        for &rule in forms {
            let m = Matcher::builder()
                .add_literal(1, flags, rule)
                .build()
                .unwrap();
            for &input in forms {
                let text = format!("!{input}!");
                let expected = matcher_rs::Match {
                    id: 1,
                    start: 1,
                    end: 1 + input.len(),
                };
                assert_eq!(m.find(&text), Some(expected), "{rule} on {text}");
                assert_eq!(m.find_all(&text), [expected]);
                assert_eq!(m.match_ids(&text), [1]);
                assert!(m.is_match(&text));
                assert_eq!(m.find_any(&text), Some(1));
            }
        }
    }
}

#[test]
fn explicit_and_generated_digits_match_in_both_directions() {
    let flags = T::NORMALIZE | T::VARIANT | T::DIGIT;
    for (symbol, digit) in [
        ("⑴", "1"),
        ("⒈", "1"),
        ("參", "3"),
        ("叄", "3"),
        ("⼀", "1"),
    ] {
        for (rule, text) in [(symbol, digit), (digit, symbol)] {
            let m = Matcher::builder()
                .add_literal(7, flags, rule)
                .build()
                .unwrap();
            for prefix in ["", &".".repeat(256)] {
                let input = format!("{prefix}{text}");
                let hit = matcher_rs::Match {
                    id: 7,
                    start: prefix.len(),
                    end: input.len(),
                };
                assert_eq!(m.find(&input), Some(hit));
                assert_eq!(m.find_all(&input), [hit]);
                assert!(m.is_match(&input));
                assert_eq!(m.match_ids(&input), [7]);
                assert_eq!(m.find_any(&input), Some(7));
            }
        }
    }
}
