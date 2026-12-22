use aho_corasick::AhoCorasick;

use super::*;

#[test]
fn large_unicode_dictionary_prefix_filter_preserves_presence() {
    let literals = (0..1_024)
        .map(|id| format!("字-{id:06}!"))
        .collect::<Vec<_>>();
    let words = literals.iter().map(String::as_str).collect::<Vec<_>>();
    let index = Index::build(&words, false).unwrap();
    let Index::Automaton { start, .. } = &index else {
        panic!("large dictionaries use the automaton backend");
    };
    assert!(matches!(start, Start::Shared(_)));

    let threshold_hit = format!("字-000000!{}", "x".repeat(8_192 - "字-000000!".len()));
    let late_hit = format!("{}字-001023!", "前置中文 ".repeat(1_024));
    let long_miss = "中文无关内容 ".repeat(2_048);
    for (text, expected) in [
        ("字-000000!".to_owned(), true),
        (threshold_hit, true),
        (format!("{}字-001023!", "前置中文 ".repeat(64)), true),
        (late_hit, true),
        ("字-009999! 无关 字-000001!".to_owned(), true),
        ("中文无关内容 ".repeat(64), false),
        (long_miss, false),
        ("中".to_owned(), false),
    ] {
        assert_eq!(index.is_match(&text), expected, "{text:?}");
        assert_eq!(
            words.iter().any(|word| text.contains(*word)),
            expected,
            "reference for {text:?}"
        );
    }

    let text = format!("{}字-000001!", "字-009999! 无关 ".repeat(512));
    let expected_start = text.rfind("字-000001!").unwrap();
    let mut hits = Vec::new();
    let _: ControlFlow<()> = index.occurrences(&text, |pattern, range| {
        hits.push((pattern, range));
        ControlFlow::Continue(())
    });
    assert!(hits.contains(&(1, expected_start..expected_start + "字-000001!".len())));
}

#[test]
fn unicode_prefix_gate_preserves_character_boundaries_and_size_threshold() {
    let small = Index::build(&["字-a", "字-b"], false).unwrap();
    let Index::Automaton { start, .. } = small else {
        panic!("multiple literals use the automaton backend");
    };
    assert!(matches!(start, Start::NonAscii));
}

#[test]
fn non_ascii_start_skips_only_impossible_prefixes() {
    let words: Vec<_> = (0..128)
        .map(|i| format!("{}词语", char::from_u32(0x4e00 + i * 5).unwrap()))
        .collect();
    for count in [32, 128] {
        let literals: Vec<_> = words[..count].iter().map(String::as_str).collect();
        let index = Index::build(&literals, false).unwrap();
        let Index::Automaton { start, .. } = &index else {
            panic!("expected the byte automaton");
        };
        assert!(matches!(start, Start::NonAscii));
        let reference = AhoCorasick::new(&literals).unwrap();
        let mut texts = vec![
            String::new(),
            "x".repeat(8),
            "x".repeat(48),
            "x".repeat(65_536),
            format!("{} trailing", words[0]),
            "无关文字".repeat(1_024),
        ];
        for offset in [63, 64, 65, 4_096] {
            texts.push(format!("{}{}🙂{}", "x".repeat(offset), words[0], words[1]));
        }
        for text in texts {
            assert_eq!(index.is_match(&text), reference.is_match(&text));
            assert_eq!(
                index.first_pattern(&text),
                reference.find(&text).map(|hit| hit.pattern().as_usize())
            );
            let mut actual = Vec::new();
            let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
                actual.push((id, range));
                ControlFlow::Continue(())
            });
            let expected: Vec<_> = reference
                .find_overlapping_iter(&text)
                .map(|hit| (hit.pattern().as_usize(), hit.range()))
                .collect();
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn ascii_start_keeps_possible_matches_before_unicode() {
    let words: Vec<_> = (0..1_024).map(|i| format!("ab中-{i:06}!")).collect();
    let literals: Vec<_> = words.iter().map(String::as_str).collect();
    let index = Index::build(&literals, false).unwrap();
    let Index::Automaton { start, .. } = &index else {
        panic!("expected the byte automaton");
    };
    assert!(matches!(start, Start::Shared(_)));
    for offset in [0, 63, 64, 65, 8_192] {
        let text = format!("{}{}", "x".repeat(offset), words[0]);
        assert!(index.is_match(&text));
        assert_eq!(index.first_pattern(&text), Some(0));
        let mut hits = Vec::new();
        let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
            hits.push((id, range));
            ControlFlow::Continue(())
        });
        assert_eq!(hits, [(0, offset..offset + words[0].len())]);
    }

    let mixed = Index::build(&["字-a", "ascii-start"], false).unwrap();
    let Index::Automaton { start, .. } = &mixed else {
        panic!("expected the byte automaton");
    };
    assert!(matches!(start, Start::Any));
    assert!(mixed.is_match("ascii-start"));
    assert_eq!(mixed.first_pattern("ascii-start"), Some(1));
}
