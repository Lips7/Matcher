use matcher_rs::{Matcher, Transform as Pt};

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
