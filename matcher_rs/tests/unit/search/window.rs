use crate::{Matcher, Transform};

#[test]
fn window_offsets_tails_and_resume_match_literal_search() {
    let mut words = [
        "AAAAA",
        "WXYZ1WXYZ",
        "abc",
        "abc\0",
        "abcd",
        "bcd",
        "xyz\0",
        "界",
        "中文",
        "a中b",
        "💡",
        "abcdefghijklmnop",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut seed = 103u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as usize
    };
    for _ in 0..128 {
        words.push(
            (0..4 + next() % 13)
                .map(|_| (b'a' + (next() % 26) as u8) as char)
                .collect(),
        );
    }
    let m = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, w)| {
            b.add_literal(i as u32, Transform::NONE, w.as_str())
        })
        .build()
        .unwrap();
    let rules = m.compiled.plain_rules().unwrap();
    let window = rules.windows("abc", false).unwrap();
    assert!(window.max_offset > 0);
    // Every AAAA anchor survives the mask, but every fifth byte fails.
    // The suffix must include a later hit and retain its absolute span.
    let burst = format!("{}{}", "🦀".repeat(192), "AAAA_".repeat(80));
    let base = window.first(rules.patterns(), &burst, false).unwrap_err();
    assert!(base >= 768 - window.max_offset && burst.is_char_boundary(base));
    let dense = format!("abc{}{}中文", "_".repeat(512), "abc".repeat(100));
    let base = window
        .scan(rules.patterns(), &dense, |_| usize::MAX)
        .unwrap_err();
    assert!(base >= 512 - window.max_offset);
    let unicode = format!("{}{}abcd", "🦀".repeat(128), "界".repeat(80));
    let base = window
        .scan(rules.patterns(), &unicode, |_| usize::MAX)
        .unwrap_err();
    assert!(base >= 512 - window.max_offset && unicode.is_char_boundary(base));
    let mut texts = vec![
        unicode,
        String::new(),
        dense,
        format!("{burst}中文"),
        format!("{burst}AAAAA"),
        burst,
        "WXYZ2WXYZ".into(),
        "WXYZ1WXYZ".into(),
        "abc\0xyz".into(),
        "abcdefghijklmnop".into(),
    ];
    for n in 0..24 {
        texts.push(format!("{}中文💡a中babcxyz", "_".repeat(n)));
    }
    for _ in 0..128 {
        let mut s = String::new();
        for _ in 0..next() % 18 {
            s.push_str(&words[next() % words.len()]);
        }
        texts.push(s);
    }
    let long = format!("{}{}abc", "🦀".repeat(2048), "AAAA_".repeat(100));
    assert!(rules.windows(&long, true).is_some());
    assert!(rules.windows(&long, false).is_none());
    texts.push(long);
    for n in [4095, 4096, 4097, 8191, 8192, 8193, 65536] {
        texts.push(format!("{}abc", "_".repeat(n - 3)));
    }
    let docs: Vec<_> = texts.iter().map(String::as_str).collect();
    let batch = m.batch_find(&docs);
    for (text, first) in texts.iter().zip(batch) {
        let mut expected: Vec<_> = words
            .iter()
            .enumerate()
            .filter_map(|(id, w)| {
                let start = text.find(w)?;
                Some((start, start + w.len(), id as u32))
            })
            .collect();
        let mut ids = m.match_ids(text);
        ids.sort_unstable();
        assert!(ids.iter().copied().eq(expected.iter().map(|hit| hit.2)));
        assert_eq!(m.is_match(text), !ids.is_empty());
        match m.find_any(text) {
            Some(id) => assert!(ids.contains(&id)),
            None => assert!(ids.is_empty()),
        }
        expected.sort_unstable();
        let mut got: Vec<_> = m
            .find_all(text)
            .into_iter()
            .map(|h| (h.start, h.end, h.id))
            .collect();
        got.sort_unstable();
        assert_eq!(got, expected);
        assert_eq!(first, m.find(text));
        assert_eq!(
            first.map(|h| (h.start, h.end, h.id)),
            expected.first().copied()
        );
    }
}
