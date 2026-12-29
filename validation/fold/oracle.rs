//! Compare merged dictionaries against independent single-rule matchers.
//! This file is also a standalone integration test for matcher_rs/tests/.
use matcher_rs::{Matcher, Transform as T};

fn check(guarded: bool, alternatives: bool, words: u32) -> usize {
    let mut rules = [
        (T::NONE, r"\b見学\b~明日"),
        (T::NORMALIZE, "見学{2,3}"),
        (T::NONE, "山山{2,}"),
        (T::NORMALIZE, "山山{3,}"),
        (T::NORMALIZE, "東京大学|京大&見学"),
        (T::NONE, "東京大学|京大&株式会社"),
        (T::NORMALIZE, "株式会社~明日"),
        (T::NONE, "株式会社|明日&見学"),
        (T::NORMALIZE, "京大&見学~明日"),
        (T::NONE, "東京~明日"),
        (T::NORMALIZE, "東京{2,}"),
        (T::NORMALIZE, "東京大学{2,}"),
        (T::NONE, r"\b東京大学\b"),
        (T::NORMALIZE, "平成|明治&東京"),
        (T::NORMALIZE, "平成{2}"),
        (T::NONE, "서울시|한글~京大"),
        (T::NORMALIZE, "서울시&한글"),
    ];
    if guarded {
        rules[12].0 = T::NORMALIZE;
    }
    if alternatives {
        rules[11].1 = "東京大学|京大{2,}";
    }

    let mut builder = Matcher::builder();
    let mut witnesses = Vec::new();
    for (id, (scope, word)) in (0u32..).zip(rules) {
        builder = builder.add_expression(id, scope, word);
        witnesses.push(
            Matcher::builder()
                .add_expression(id, scope, word)
                .build()
                .unwrap(),
        );
    }
    let filler = |i| format!("{}雪", char::from_u32(0x6000 + i).unwrap());
    for i in 0..words {
        let expr = format!(r"\b{}\b", filler(i));
        builder = builder.add_expression(i + 100, T::NONE, expr.clone());
        // No other generated string contains 雪.
        if i == 0 || i == words - 1 {
            witnesses.push(
                Matcher::builder()
                    .add_expression(100 + i, T::NONE, expr)
                    .build()
                    .unwrap(),
            );
        }
    }
    let matcher = builder.build().unwrap();
    let mut docs = vec![String::new(), "京大 東京大学".to_owned()];
    if alternatives {
        let h = matcher.find_all("京大 東京大学");
        assert_eq!(
            h.iter().find(|hit| hit.id == 11).unwrap().range(),
            0.."京大 東京大".len()
        );
    }
    for pad in [
        0, 3, 15, 62, 63, 64, 115, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 191,
        252, 255, 256, 257, 511, 512, 4095, 4096, 4097,
    ] {
        for s in [
            "見学",
            "™見学™",
            "見学，⾒学",
            "⾒学 ⾒学 ⾒学",
            "平成㍻平成",
            "東京大学 見学",
            "㍻㍻東京 明日",
            "😀京大 東京大学",
            "株式会社 京大",
            "㍿ 東京大学",
            "Ａ見学 見学",
            "京大 서울시 한글",
            "山山山",
            "山山山山",
            "東京大学東京大学 明日",
            "明日 見学",
        ] {
            docs.push(format!("{}{s}{}", " ".repeat(pad), " ".repeat(pad)));
        }
        docs.push(format!(
            "{}{} {}",
            " ".repeat(pad),
            filler(0),
            filler(words - 1)
        ));
    }
    for s in ["山山山", "⾒学™", "見学㍻", "東京大学", "㍿", "서울시 한글"] {
        docs.push(format!("{} 明日", s.repeat(600)));
    }
    let slices: Vec<_> = docs.iter().map(String::as_str).collect();
    let mut positions = matcher.batch_find_all(&slices);
    let mut ids = matcher.batch_match_ids(&slices);
    let first = matcher.batch_find(&slices);
    let any = matcher.batch_find_any(&slices);
    let found = matcher.batch_is_match(&slices);
    for (i, text) in slices.iter().enumerate() {
        let expected: Vec<_> = witnesses.iter().filter_map(|m| m.find(text)).collect();
        let earliest = expected
            .iter()
            .min_by_key(|h| (h.start, h.end, h.id))
            .copied();
        let matched: Vec<_> = expected.iter().map(|h| h.id).collect();
        let mut actual = matcher.find_all(text);
        let mut identifies = matcher.match_ids(text);
        actual.sort_by_key(|h| h.id);
        positions[i].sort_by_key(|h| h.id);
        identifies.sort_unstable();
        ids[i].sort_unstable();
        assert_eq!(actual, expected, "doc {i}");
        assert_eq!(positions[i], expected, "doc {i}");
        assert_eq!(identifies, matched);
        assert_eq!(ids[i], matched);
        assert_eq!(matcher.find(text), earliest);
        assert_eq!(first[i], earliest);
        assert_eq!(matcher.is_match(text), !matched.is_empty());
        assert_eq!(found[i], !matched.is_empty());
        for witness in [matcher.find_any(text), any[i]] {
            assert_eq!(witness.is_some(), !matched.is_empty());
            assert!(witness.is_none_or(|id| matched.contains(&id)));
        }
    }
    docs.len()
}

#[test]
fn shared_non_ascii_scans() {
    let mut count = 0;
    for guarded in [false, true] {
        for alternatives in [false, true] {
            for words in [128, 512, 2048] {
                count += check(guarded, alternatives, words);
            }
        }
    }
    println!("Matched {count} document/dictionary combinations on 10 contracts.");
}
