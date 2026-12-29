use crate::{Matcher, Transform, compiler::WindowGoal};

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
    let window = rules.windows("abc", WindowGoal::Any).unwrap();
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
    assert!(rules.windows(&long, WindowGoal::First).is_some());
    assert_eq!(
        rules.windows(&long, WindowGoal::Any).is_some(),
        window.vectorized()
    );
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

#[test]
fn vector_filter_keeps_triples_in_every_lane_with_any_following_byte() {
    use super::Windows;
    use std::ops::ControlFlow;
    if crate::search::simd::Backend::detect().is_none() {
        return;
    }
    let words = [
        "abc", "abcdef", "bcdx", "efgh", "ijkl", "mnop", "qrst", "uvwx", "yzab", "0123", "4567",
        "8901", "2345", "6789", "abcd", "abcdé", "💡",
    ];
    let window = Windows::build(&words, None).unwrap();
    let masks = window.pairs.unwrap();
    for lane in 0..64 {
        let mut block = [0; 67];
        block[lane..lane + 3].copy_from_slice(b"abc");
        for byte in 0..=255 {
            block[lane + 3] = byte;
            let found = masks.backend.scan(&masks.tables, &block, |i, mask| {
                if i == lane {
                    ControlFlow::Break(mask)
                } else {
                    ControlFlow::Continue(())
                }
            });
            assert_ne!(found.break_value().unwrap() & 1, 0);
        }
    }
}

#[test]
fn shared_prefix_sample_selects_a_scanner_without_discarding_late_matches() {
    if crate::search::simd::Backend::detect().is_none() {
        return;
    }
    let word = |id: u32| format!("customer-{:08x}", id.wrapping_mul(0x9e37_79b9));
    let matcher = (0..32)
        .fold(Matcher::builder(), |builder, id| {
            builder.add_literal(id, Transform::NONE, word(id))
        })
        .build()
        .unwrap();
    let rules = matcher.compiled.plain_rules().unwrap();
    for (unit, vector) in [("account updated ", false), ("customer-other ", true)] {
        let prefix = unit.repeat(512);
        let text = format!("{prefix}{}", word(31));
        for goal in [WindowGoal::All, WindowGoal::Any, WindowGoal::First] {
            assert_eq!(rules.windows(&text, goal).is_some(), vector);
        }
        assert_eq!(matcher.find(&text).unwrap().start, prefix.len());
        assert_eq!(matcher.find_any(&text), Some(31));
        assert_eq!(matcher.match_ids(&text), [31]);
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[test]
fn avx2_falls_back_to_wider_tables_when_the_small_filter_saturates() {
    use super::{Entry, pairs};
    use crate::search::simd::Backend;
    let Some(cpu) = Backend::supported().find(|b| b.rows() == 32) else {
        return;
    };
    let entries: Vec<_> = (0..96)
        .map(|id| Entry {
            edges: [0; 2],
            bytes: u32::from_le_bytes([id as u8; 4]),
            pattern: id,
            offset: 0,
            len: 4,
        })
        .collect();
    for (size, rows) in [(32, Some(16)), (48, Some(32)), (64, Some(32)), (96, None)] {
        let masks = pairs::build(&entries[..size], cpu);
        assert_eq!(masks.map(|m| m.backend.rows()), rows, "size={size}");
    }
}

#[test]
fn vector_witness_preserves_every_anchor_and_the_last_triple() {
    use super::Windows;
    use crate::search::Patterns;
    if crate::search::simd::Backend::detect().is_none() {
        return;
    }
    // Exercise rounds of bucket assignments with and without a reserved
    // triple bit. Check every possible lane and the final scalar tail.
    for triples in [false, true] {
        let mut words: Vec<String> = (0..32u32)
            .map(|i| format!("key{:08x}", i.wrapping_mul(0x9e37_79b9)))
            .collect();
        if triples {
            words.push("界".into());
        }
        let mut text = String::new();
        let ends: Vec<_> = words
            .iter()
            .map(|word| {
                text.push_str(word);
                text.len() as u32
            })
            .collect();
        let patterns = Patterns {
            text: &text,
            ends: &ends,
        };
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        let w = Windows::build(&words, None).unwrap();
        assert!(w.vectorized());
        for (i, word) in words.iter().enumerate() {
            for n in 0..64 {
                let input = format!("{}{word}{}", "_".repeat(64 + n), "_".repeat(64 - n));
                assert_eq!(w.any(patterns, &input), Ok(Some(i)));
                let tail = format!("{}{word}", "_".repeat(64 + n));
                assert_eq!(w.any(patterns, &tail), Ok(Some(i)));
            }
            // Cover the masked-load boundary with the last admissible
            // start, including the final three-byte pattern.
            for len in [32, 63, 64, 65, 66, 67] {
                let input = format!("{}{word}", "_".repeat(len - word.len()));
                assert_eq!(w.any(patterns, &input), Ok(Some(i)));
            }
        }
    }
}

fn unicode_window_fixture() -> (Matcher, [&'static str; 17]) {
    let words = [
        "中国人民",
        "東京都市",
        "산업기술",
        "животное",
        "παιχνίδι",
        "שעתיים",
        "المدينة",
        "खिड़की",
        "💡🌱🍋🚲",
        "écriture",
        "čištění",
        "αριστερά",
        "высокий",
        "浙江大学",
        "청소년기",
        "台北車站",
        "北海道庁",
    ];
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (id, word)| {
            b.add_literal(id as u32, Transform::NONE, *word)
        })
        .build()
        .unwrap();
    (matcher, words)
}

#[test]
fn unicode_batch_witnesses_cover_ascii_prefix_and_row_cutoffs() {
    let (matcher, words) = unicode_window_fixture();
    // Each positive row contains exactly one literal, so even arbitrary
    // witnesses must agree with the ID selected by the row generator.
    for len in [63, 64, 65, 127, 128, 129] {
        let mut rows = vec!["a".repeat(len), String::new()];
        let mut expected = vec![None, None];
        for (id, word) in words.iter().enumerate() {
            let last = len - word.len();
            for start in [0, 15, 63, 64, last].map(|n| n.min(last)) {
                rows.push(format!(
                    "{}{word}{}",
                    "a".repeat(start),
                    "b".repeat(last - start)
                ));
                expected.push(Some(id as u32));
            }
        }
        let texts: Vec<_> = rows.iter().map(String::as_str).collect();
        assert_eq!(matcher.batch_find_any(&texts), expected);
        assert!(
            matcher
                .batch_is_match(&texts)
                .into_iter()
                .eq(expected.iter().map(Option::is_some))
        );
    }
}

#[test]
fn unicode_windows_resume_after_an_interior_anchor() {
    let (matcher, words) = unicode_window_fixture();
    let rules = matcher.compiled.plain_rules().unwrap();
    let patterns = rules.patterns();
    let Some(windows) = rules.windows("中国人民", WindowGoal::Any) else {
        assert!(crate::search::simd::Backend::detect().is_none());
        return;
    };
    assert!(windows.vectorized());
    // Repeat a four-byte anchor rounded out to whole scalars. No complete
    // word appears, so the witness scan must reject its dense prefix.
    let entry = windows
        .entries
        .iter()
        .find(|e| rules.id(e.pattern as usize) == 0)
        .unwrap();
    let pos = usize::from(entry.offset);
    let word = words[0];
    let decoy = &word[word.floor_char_boundary(pos)..word.ceil_char_boundary(pos + 4)];
    let prefix = format!("{}{}", "空".repeat(60), decoy.repeat(128));
    let base = windows.any(patterns, &prefix).unwrap_err();
    assert!(base > 0 && prefix.is_char_boundary(base));
    assert!(!matcher.is_match(&prefix));
    for (id, word) in words.iter().enumerate() {
        for pad in [0, 31, 63, 4095, 4096] {
            let input = format!("{prefix}{}{word}", " ".repeat(pad));
            let hit = matcher.find(&input).unwrap();
            assert_eq!(hit.id, id as u32);
            assert_eq!(hit.start..hit.end, prefix.len() + pad..input.len());
            assert_eq!(matcher.find_any(&input), Some(hit.id));
            assert_eq!(matcher.match_ids(&input), [hit.id]);
            assert_eq!(matcher.find_all(&input), [hit]);
        }
    }
}
