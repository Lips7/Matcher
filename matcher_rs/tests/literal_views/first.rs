use matcher_rs::{Matcher, Transform as Pt};

#[test]
fn later_normalize_view_keeps_earlier_starts_and_ties() {
    let matcher = Matcher::builder()
        .add_literal(9, Pt::DELETE, "beta")
        .add_literal(2, Pt::NORMALIZE, "beta")
        .add_literal(3, Pt::NORMALIZE, "ffibetaomega")
        .build()
        .unwrap();
    let prefix = "界".repeat(700);
    for (input, id) in [("beta", 2), ("ﬃbetaＯＭＥＧＡ", 3), ("be-ta", 9)] {
        let text = format!("{prefix}{input}{}", "🙂".repeat(4096));
        let hit = matcher.find(&text).unwrap();
        assert_eq!(
            (hit.id, hit.start, hit.end),
            (id, prefix.len(), prefix.len() + input.len())
        );
    }
}

#[test]
fn first_literal_keeps_later_end_with_earlier_start() {
    let matcher = Matcher::builder()
        .add_expression(7, Pt::NONE, "abcdef")
        .add_expression(1, Pt::NONE, "bc")
        .add_expression(2, Pt::NONE, "cdef")
        .add_expression(3, Pt::NONE, "z")
        .build()
        .unwrap();
    let hit = matcher.find("xxabcdef z").unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (7, 2..8));
}

#[test]
fn first_literal_preserves_end_and_rule_ties() {
    let matcher = Matcher::builder()
        .add_expression(9, Pt::NONE, "abc")
        .add_expression(4, Pt::NONE, "ab")
        .add_expression(2, Pt::NONE, "ab")
        .add_expression(1, Pt::NORMALIZE, "abc")
        .build()
        .unwrap();
    let hit = matcher.find("xxabc").unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (2, 2..4));
}

#[test]
fn first_folded_literal_keeps_earlier_starts_shorter_ends_and_shared_ids() {
    let fold = Pt::VARIANT | Pt::NORMALIZE;
    let matcher = Matcher::builder()
        .add_literal(1, fold, "bc")
        .add_literal(2, fold, "国abcdef")
        .add_literal(9, fold, "国abcde")
        .add_literal(4, fold, "国abcde")
        .build()
        .unwrap();
    for prefix in ["", "界", &"x".repeat(4096)] {
        for (source, width) in [("國ABCDEF", 8), ("國ＡBCDEF", 10)] {
            let text = format!("{prefix}{source}");
            let hit = matcher.find(&text).unwrap();
            assert_eq!(
                (hit.id, hit.start, hit.end),
                (4, prefix.len(), prefix.len() + width)
            );
            assert_eq!(matcher.batch_find(&[&text]), [Some(hit)]);
        }
    }
}

#[test]
fn first_literal_compares_projected_expansion_ranges() {
    let matcher = Matcher::builder()
        .add_expression(2, Pt::NORMALIZE, "ffi")
        .add_expression(1, Pt::NORMALIZE, "i")
        .add_expression(3, Pt::NORMALIZE, "f")
        .build()
        .unwrap();
    let hit = matcher.find("xﬃ").unwrap();
    assert_eq!((hit.id, hit.start..hit.end), (1, 1..4));
}

#[test]
fn first_plain_matches_raw_reference() {
    for large in [false, true] {
        let mut words = if large {
            ["甲乙丙丁戊己", "乙丙", "丙丁戊己", "天地", "天地人", "中文"]
        } else {
            ["abcdef", "bc", "cdef", "xy", "xyz", "中🙂"]
        }
        .map(str::to_owned)
        .to_vec();
        if large {
            words = ["一", "偁", "悂", "烃"]
                .map(str::to_owned)
                .into_iter()
                .chain(words)
                .collect();
            words.extend(
                (0..1_024).map(|i| format!("{}词语", char::from_u32(0x4e00 + i * 5).unwrap())),
            );
        }
        let mut builder = Matcher::builder();
        for (id, word) in words.iter().enumerate() {
            builder = builder.add_expression(id as u32, Pt::NONE, word.as_str());
        }
        let matcher = builder.build().unwrap();
        let long_miss = "🙂无关".repeat(512);
        let texts = [
            String::new(),
            "🙂前abcdef后".into(),
            "一词语偁悂烃".into(),
            long_miss.clone(),
            format!("{long_miss}abcbabcdef"),
            format!("零🙂甲乙丙丁戊己abcdef{long_miss}"),
            format!("🙂天地人xyz{long_miss}"),
            format!("{}abcdef", "x".repeat(4_097)),
        ];
        for text in texts {
            let expected = words
                .iter()
                .enumerate()
                .filter_map(|(id, word)| {
                    text.find(word.as_str())
                        .map(|start| (start, start + word.len(), id as u32))
                })
                .min();
            let actual = matcher.find(&text).map(|hit| (hit.start, hit.end, hit.id));
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn first_across_streams_waits_for_deletion_gaps_and_scalar_ties() {
    let mut builder = Matcher::builder();
    for i in 0..8 {
        for (id, stage) in [(100 + i, Pt::DELETE), (200 + i, Pt::NORMALIZE)] {
            builder = builder.add_literal(id, stage, format!("unrelatedmarker{i}"));
        }
    }
    let matcher = builder
        .add_literal(9, Pt::DELETE, "ab")
        .add_literal(8, Pt::DELETE, "xy")
        .add_literal(7, Pt::NORMALIZE, "-")
        .add_literal(6, Pt::NORMALIZE, "xy")
        .add_literal(5, Pt::NORMALIZE, "f")
        .add_literal(4, Pt::NORMALIZE, "ffi")
        .build()
        .unwrap();
    // Keep the midpoint non-ASCII even when the first two letters are far apart.
    let tail = "界".repeat(4096);
    let gap = "-".repeat(8192);
    for (input, id, span) in [
        (format!("a{gap}b"), 9, 0..8194),
        (format!("a{gap}c"), 7, 1..2),
        ("xy".into(), 6, 0..2),
        ("ﬃ".into(), 4, 0..3),
    ] {
        let hit = matcher.find(&format!("{input}{tail}")).unwrap();
        assert_eq!((hit.id, hit.start..hit.end), (id, span));
    }
}

#[test]
fn first_normalized_literal_keeps_crossing_starts_and_expansion_ties() {
    let matcher = Matcher::builder()
        .add_literal(1, Pt::NORMALIZE, "bc")
        .add_literal(7, Pt::NORMALIZE, "abcffiz")
        .add_literal(5, Pt::NORMALIZE, "abcffiz")
        .add_literal(9, Pt::NORMALIZE, "界面")
        .build()
        .unwrap();
    for len in [4095, 4096, 8192, 16383, 16384] {
        for start in [0, 59, 60, 61, 62, 63, 64, 65, 200] {
            let input = "ABCﬃZ";
            let text = format!(
                "{}{input}{}",
                "x".repeat(start),
                "x".repeat(len - start - input.len())
            );
            let hit = matcher.find(&text).unwrap();
            assert_eq!(
                (hit.id, hit.start, hit.end),
                (5, start, start + input.len())
            );
            assert_eq!(matcher.batch_find(&[&text]), [Some(hit)]);
        }
        assert_eq!(matcher.find(&format!("界{}", "x".repeat(len))), None);
    }
}
