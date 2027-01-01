use crate::{Matcher, Transform};

#[test]
fn small_dictionary_matches_each_start_and_fallback_tail() {
    let words = [
        "aaaab", "aaaabc", "aaaaaaac", "abc", "a🦀", "bcde", "cde", "xyz", "ab中文", "中文", "中a",
        "🦀😃", "é中", "字节", "éé", "zzzzz",
    ];
    for n in [4, 8, 9, 12, 16] {
        let m = words[..n]
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (i, w)| {
                b.add_literal((20 - i) as u32, Transform::NONE, *w)
            })
            .build()
            .unwrap();
        if n >= 8 && crate::search::simd::Backend::detect().is_some() {
            assert!(matches!(
                m.compiled.plain_rules().unwrap().scan,
                crate::compiler::PlainIndex::Small(_)
            ));
        }
        for len in (0..=80).chain([127, 128, 129, 4095, 4096, 4097]) {
            for content in [
                "aaaabcde",
                "é中文xyz",
                "🦀😃aaaab",
                "cde🦀😃",
                "zzzzz中a",
                "",
            ] {
                let text = format!(
                    "{}{}{}{}",
                    ".".repeat(len),
                    content,
                    "a".repeat(128),
                    words[n - 1]
                );
                let mut expected: Vec<_> = words[..n]
                    .iter()
                    .enumerate()
                    .filter_map(|(i, w)| {
                        let start = text.find(*w)?;
                        Some((start, start + w.len(), (20 - i) as u32))
                    })
                    .collect();
                expected.sort_unstable();
                let mut got: Vec<_> = m
                    .find_all(&text)
                    .iter()
                    .map(|h| (h.start, h.end, h.id))
                    .collect();
                got.sort_unstable();
                assert_eq!(got, expected);
                assert_eq!(
                    m.find(&text).map(|h| (h.start, h.end, h.id)),
                    expected.first().copied()
                );
                let mut ids = m.match_ids(&text);
                ids.sort_unstable();
                let mut expected_ids: Vec<_> = expected.iter().map(|v| v.2).collect();
                expected_ids.sort_unstable();
                assert_eq!(ids, expected_ids);
                assert!(m.find_any(&text).is_some_and(|id| ids.contains(&id)));
            }
        }
    }
}

#[test]
fn two_byte_spellings_cover_the_final_start_and_shared_buckets() {
    let words = [
        "ab", "abc", "ad", "ae", "af", "ag", "ah", "ai", "aj", "ak", "al", "am", "an", "ao", "é",
        "à",
    ];
    check_small(&words);
    check_small(&["音乐", "音频", "播放", "é"]);
}

fn check_small(words: &[&str]) {
    let m = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, w)| {
            b.add_literal(i as u32, Transform::NONE, *w)
        })
        .build()
        .unwrap();
    if crate::search::simd::Backend::detect().is_some() {
        assert!(matches!(
            m.compiled.plain_rules().unwrap().scan,
            crate::compiler::PlainIndex::Small(_)
        ));
    }
    for n in [0, 1, 15, 16, 31, 32, 61, 62, 63, 64, 65, 95, 127, 128] {
        for end in [
            "ab",
            "abc",
            "é",
            "à",
            "éab",
            "abcé",
            "xx",
            "猫",
            "🦀",
            "ababcà",
            "aj",
            "ajab",
            "!\"",
            "!\"#",
            "!\"#abc",
            "ᡢᡢᡢab",
            "a\"a\"a\"ab",
            "播放音乐é",
            "猫音频",
        ] {
            let text = format!("{}{end}", ".".repeat(n));
            let mut expected: Vec<_> = words
                .iter()
                .enumerate()
                .filter_map(|(i, w)| {
                    let at = text.find(*w)?;
                    Some((at, at + w.len(), i as u32))
                })
                .collect();
            expected.sort_unstable();
            assert_eq!(m.is_match(&text), !expected.is_empty());
            assert_eq!(
                m.batch_is_match(&[&text, ""]),
                [!expected.is_empty(), false]
            );
            assert_eq!(
                m.find(&text).map(|h| (h.start, h.end, h.id)),
                expected.first().copied()
            );
            let mut hits: Vec<_> = m
                .find_all(&text)
                .iter()
                .map(|h| (h.start, h.end, h.id))
                .collect();
            hits.sort_unstable();
            assert_eq!(hits, expected);
        }
    }
}

#[test]
fn sampled_batch_prefixes_do_not_hide_crossing_matches() {
    let words = ["中国", "서울", "東京", "εδώ", "город", "בית", "فندق"];
    let m = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, w)| {
            b.add_literal(i as u32, Transform::NONE, *w)
        })
        .build()
        .unwrap();
    let padding = ".".repeat(128);
    let early = format!("서울{padding}");
    let crossing = format!("{}中国{padding}", ".".repeat(15));
    let mut docs = [
        early.as_str(),
        "",
        &crossing,
        "東京",
        &padding,
        &crossing,
        "בית",
        &early,
    ];
    for _ in 0..docs.len() {
        assert_eq!(m.batch_is_match(&docs), docs.map(|s| m.is_match(s)));
        assert_eq!(m.batch_find_any(&docs), docs.map(|s| m.find_any(s)));
        docs.rotate_left(1);
    }
}
