use matcher_rs::{Matcher, MatcherError, RuleError, RuleKind, Transform as T};

fn check(flags: T, expression: &str, text: &str, expected: Option<&str>) {
    let m = Matcher::builder()
        .add_expression(7, flags, expression)
        .build()
        .unwrap();
    let hit = expected.map(|s| {
        let start = text.find(s).unwrap();
        matcher_rs::Match {
            id: 7,
            start,
            end: start + s.len(),
        }
    });
    assert_eq!(m.is_match(text), hit.is_some(), "{expression} on {text}");
    assert_eq!(m.find_any(text), hit.map(|h| h.id));
    assert_eq!(m.match_ids(text), hit.map(|h| h.id).as_slice());
    assert_eq!(m.find(text), hit);
    assert_eq!(m.find_all(text), hit.as_slice());
    assert_eq!(m.batch_find(&[text, "", text]), [hit, None, hit]);
}

#[test]
fn explicit_counts_and_overlaps() {
    for (expr, text, proof) in [
        ("无{2}", "无法无天", Some("无法无")),
        ("无{2}", "无", None),
        ("无{2}", "无无无", None),
        ("无{2,}", "无无无", Some("无无")),
        ("天&无{0,2}", "天", Some("天")),
        ("天&无{0,2}", "无法无天", Some("天")),
        ("天&无{0,2}", "天无无无", None),
        ("天&无{0}", "天无", None),
        ("天&无{0,0}", "天", Some("天")),
        ("天&无{1,2}", "无无天", Some("无无天")),
        ("天&无{1,2}", "天", None),
        ("aa{2}", "aaa", Some("aaa")),
        ("aa{2}", "aaaa", None),
        ("苹果|香蕉{2}", "苹果香蕉", Some("苹果香蕉")),
        ("a|a{2}", "a", None),
        ("a&a", "a", Some("a")),
        ("x~a~a", "xa", None),
        ("x&a{0,1}", "xa", Some("x")),
        ("a{1,3}&a{2,4}", "aa", Some("aa")),
        ("a{1,3}&a{2,4}", "aaaa", None),
    ] {
        check(T::NONE, expr, text, proof);
    }
}

#[test]
fn counts_apply_per_view_and_normalized_duplicates_are_idempotent() {
    check(T::NONE, "x{1,2}", "xx", Some("x"));
    check(T::NORMALIZE, "x~A~a", "xa", None);
    check(T::NORMALIZE, "A&a", "a", Some("a"));
    check(T::NORMALIZE, "s{2}", "ß", Some("ß"));
    check(T::NORMALIZE, "A|a{2}", "a", None);
    check(T::DELETE, "ab{2}", "ab", None);
    check(T::DELETE, "ab{2}&a-b", "ab a-b", Some("ab a-b"));
    check(T::DELETE, "ab{1}&a-b", "ab a-b", None);
    check(T::NONE, r"\bcat\b{2}", "猫，cat。cat！", Some("cat。cat"));
    for text in ["猫cat", "caté", "cat９", "_cat", "cat_"] {
        check(T::NONE, r"\bcat\b", text, None);
    }
}

#[test]
fn upper_bounds_observe_late_vetoes_in_mixed_plans() {
    let mut b = Matcher::builder().add_expression(0, T::NONE, "x{2}");
    for id in 1..32 {
        b = b.add_expression(id, T::NORMALIZE, "x{2}").add_literal(
            100 + id,
            T::NONE,
            format!("missing{id}"),
        );
    }
    let m = b.build().unwrap();
    let prefix = format!("xx{}", " ".repeat(16384));
    let excess = format!("{prefix}x");
    for text in [&prefix, &excess, &prefix] {
        let expected = if text == &prefix { 32 } else { 0 };
        assert_eq!(m.is_match(text), expected != 0);
        assert_eq!(m.find_any(text).is_some(), expected != 0);
        assert_eq!(m.match_ids(text).len(), expected);
        assert_eq!(m.find_all(text).len(), expected);
        assert_eq!(m.find(text).map(|h| h.id), (expected != 0).then_some(0));
    }
}

#[test]
fn invalid_bounds_fail_and_literal_braces_round_trip() {
    for expr in [
        "x{}",
        "x{,2}",
        "x{2,1}",
        "x{0,}",
        "x{1,2,3}",
        "x{-1}",
        "x{+1}",
        "x{2}y",
        "x{1}|y",
        "x}",
        "x{",
        "x~y{2}",
        "x~y{2,}",
        "x{18446744073709551616}",
    ] {
        assert!(
            matches!(
                Matcher::builder().add_expression(1, T::NONE, expr).build(),
                Err(MatcherError::InvalidRule {
                    reason: RuleError::InvalidCount,
                    ..
                })
            ),
            "{expr}"
        );
    }
    for expr in ["x{0}", "x{0,2}", "x{0,0}~y"] {
        assert!(matches!(
            Matcher::builder().add_expression(1, T::NONE, expr).build(),
            Err(MatcherError::InvalidRule {
                reason: RuleError::MissingPositiveSegment,
                ..
            })
        ));
    }
    let m = Matcher::builder()
        .add_literal(1, T::NONE, "a{2}")
        .add_expression(2, T::NONE, "a{2}")
        .build()
        .unwrap();
    assert_eq!(m.rule(1).unwrap().kind, RuleKind::Literal);
    assert_eq!(m.rule(2).unwrap().kind, RuleKind::Expression);
    assert_eq!(m.match_ids("a{2}"), [1]);
    assert_eq!(m.match_ids("aa"), [2]);
}

#[test]
fn equivalent_conditions_intersect_after_normalization() {
    for expr in ["a~a", "A~a", "a{2}&a{3}", "a|b{2,}&b|a{0,1}"] {
        assert!(matches!(
            Matcher::builder()
                .add_expression(1, T::NORMALIZE, expr)
                .build(),
            Err(MatcherError::InvalidRule {
                reason: RuleError::Unsatisfiable,
                ..
            })
        ));
    }
    check(T::NORMALIZE, "A{1,3}&a{2,}", "aa", Some("aa"));
    check(T::NORMALIZE, "A{1,3}&a{2,}", "a", None);
    check(T::NORMALIZE, "A{1,3}&a{2,}", "aaaa", None);
}

#[test]
fn invalid_bounds_and_forbidden_alternatives_do_not_claim_ids() {
    for expression in [
        "x{0,4294967295}&x{1}",
        "x{4294967295}",
        "a~a|b",
        "a|b~a~b",
        r"\ba\b~a",
        r"a~\ba|a",
    ] {
        let matcher = Matcher::builder()
            .add_expression(1, T::NONE, expression)
            .add_literal(1, T::NONE, "fallback")
            .build()
            .unwrap();
        assert_eq!(matcher.rule(1).unwrap().text, "fallback", "{expression}");
    }
    let matcher = Matcher::builder()
        .add_expression(1, T::NONE, r"a~\ba\b")
        .build()
        .unwrap();
    assert!(matcher.is_match("cat"));
}

#[test]
fn boundaries_and_contained_count_limits_are_normalized() {
    for (flags, expression) in [
        (T::NONE, r"!~\b!"),
        (T::NONE, r"!{2}&\b!{1}"),
        (T::NORMALIZE, r"！~\b!"),
        (T::NONE, "a{2}&a|b{0,1}"),
        (T::NONE, "a|b{2}&a{0}&b{0,1}"),
        (T::NONE, r"\ba\b{2}&a{0,1}"),
    ] {
        let matcher = Matcher::builder()
            .add_expression(1, flags, expression)
            .add_literal(1, T::NONE, "fallback")
            .build()
            .unwrap();
        assert_eq!(matcher.rule(1).unwrap().text, "fallback", "{expression}");
    }
    check(T::NONE, "a|b{2}&a{0,1}", "bb", Some("bb"));
    check(T::NONE, r"a{2,}&\ba{0,1}", "aaa", Some("aa"));
    check(T::NONE, r"\b!\b", "a!b", Some("!"));
}

#[test]
fn independent_upper_bounds_respect_guards_and_normalized_alternatives() {
    for (flags, expression) in [
        (T::NONE, "a|b{3}&a{0,1}&b{0,1}"),
        (T::NONE, "a|b|c{3}&a|b{0,1}&c{0,1}"),
        (T::NONE, "a|b|c{3}&a|b{0,1}&c{0,1}&a|d|e{0,2}"),
        (T::NONE, "a|b|c|d{3}&a|b{0,1}&c|d{0,1}&b|c{0,1}"),
        (T::NONE, "a|b{3}&a|z{0,1}&b{0,1}~z"),
        (T::NONE, r"\ba|b|c{3}&a|b{0,1}&c{0,1}"),
        (T::NORMALIZE, "Ａ|b|Ｃ|d{5,}&a|Ｂ{0,2}&c|D{0,2}"),
        (T::NONE, "a|b|c{3}&a|b{0,1}&a{0,1}&c{0,1}"),
        (T::NONE, "a|b|c{4}&a|b{0,2}&a{0,1}&c{0,1}"),
        (T::NONE, "a|b|c{4}&a|b{0,3}&a{0,1}&b{0,1}&c{0,1}"),
        (T::NORMALIZE, "Ａ|B|b{3,}&a{0,1}&b{0,1}"),
        (T::NONE, r"\ba|b|c{4}&a{0,1}&b{0,2}~c"),
        (T::DELETE, "a|b{3}&a{0,1}&b{0,1}"),
    ] {
        let m = Matcher::builder()
            .add_expression(1, flags, expression)
            .add_literal(1, T::NONE, "fallback")
            .build()
            .unwrap();
        assert_eq!(m.rule(1).unwrap().text, "fallback", "{expression}");
    }
    check(T::NONE, "a|b|c{2}&a|b{0,1}&c{0,1}", "ac", Some("ac"));
    check(T::NONE, r"a|b|c{3}&\ba|b{0,1}&c{0,1}", "aaa", Some("aaa"));
    check(T::NONE, "a|b{2}&a{0,1}&b{0,1}", "ab", Some("ab"));
    check(T::NONE, r"a|b{3}&\ba{0,1}&b{0,1}", "aab", Some("aab"));
    check(T::NONE, "a|b|c{3}&a{0,1}&b{0,1}", "ccc", Some("ccc"));
    let m = Matcher::builder()
        .add_expression(
            1,
            T::NONE,
            "a|b{4294967295,}&a{0,4294967294}&b{0,4294967294}",
        )
        .build()
        .unwrap();
    assert!(m.rule(1).is_some());
}

#[test]
fn nonword_edges_do_not_cancel_the_opposite_guard() {
    for (expr, text, proof) in [
        (r"\b-cat\b", "猫-cat!", Some("-cat")),
        (r"\b-cat\b", "猫-cat猫", None),
        (r"\bcat-\b", "!cat-猫", Some("cat-")),
        (r"\bcat-\b", "猫cat-猫", None),
        (r"\b-cat\b|-cat~dog", "猫-cat猫", Some("-cat")),
        (r"\b-cat\b|-cat~dog", "猫-cat猫dog", None),
    ] {
        check(T::NONE, expr, text, proof);
    }
}

#[path = "fixtures/count_oracle.rs"]
mod count_oracle;

#[test]
fn intersecting_caps_agree_with_independent_counts() {
    for bits in 0..81 {
        let caps = std::array::from_fn(|i| 1 + bits / 3usize.pow(i as u32) % 3);
        for need in 1..=7 {
            let text = &"acdbbaac"[..need];
            count_oracle::check(need, caps, &format!("猫{text}!"));
        }
    }
}

#[test]
fn large_groups_keep_shared_caps_and_uncovered_alternatives() {
    let words: Vec<_> = (0..256).map(|i| format!("t{i:03}")).collect();
    let group = words.join("|");
    let bounds = words
        .chunks(16)
        .map(|chunk| format!("&{}{{0,1}}", chunk.join("|")))
        .collect::<String>();
    let impossible = format!("{group}{{17,}}{bounds}&t000|t016{{0,1}}");
    assert!(
        Matcher::builder()
            .add_expression(1, T::NONE, impossible)
            .build()
            .is_err()
    );
    let possible = format!("{group}|x{{17,}}{bounds}");
    check(
        T::NONE,
        &possible,
        "xxxxxxxxxxxxxxxxx",
        Some("xxxxxxxxxxxxxxxxx"),
    );
}

#[test]
fn sparse_limits_only_constrain_their_own_literals() {
    let unrelated = (0..512)
        .map(|i| format!("&unrelated{i}{{0,1}}"))
        .collect::<String>();
    let valid = format!("a|b{{2,}}&a{{0,1}}&b{{0,1}}{unrelated}");
    check(T::NONE, &valid, "ab", Some("ab"));
    let invalid = format!("a|b{{3,}}&a{{0,1}}&b{{0,1}}{unrelated}");
    let m = Matcher::builder()
        .add_expression(1, T::NONE, invalid)
        .add_literal(1, T::NONE, "fallback")
        .build()
        .unwrap();
    assert_eq!(m.rule(1).unwrap().text, "fallback");
}

#[test]
fn rejected_rules_leave_no_terms_or_limits_for_the_next_rule() {
    let matcher = Matcher::builder()
        .add_expression(1, T::NONE, "a{2,3}~blocked")
        .add_expression(2, T::NORMALIZE, "stale&")
        .add_expression(2, T::NORMALIZE, "A~a")
        .add_expression(2, T::NONE, "b{0,1}~stale")
        .add_expression(2, T::NORMALIZE, "b|B{2}&c~d")
        .add_literal(3, T::NONE, "猫")
        .build()
        .unwrap();
    assert_eq!(matcher.rule(2).unwrap().text, "b|B{2}&c~d");
    for (text, expected) in [
        ("aa", &[1][..]),
        ("aa blocked", &[]),
        ("BbC", &[2]),
        ("BbC stale", &[2]),
        ("BbCd", &[]),
        ("bbbc", &[]),
        ("猫", &[3]),
    ] {
        assert_eq!(matcher.match_ids(text), expected, "{text}");
    }
}
