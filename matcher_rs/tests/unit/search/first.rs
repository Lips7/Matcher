use super::*;

#[test]
fn first_in_preserves_cross_block_winners() {
    let mut words = ["ab", "abc", "zabxyz", "needle", "中", "🙂中"];
    words.sort();
    let index = Index::direct_dfa(&words, false).unwrap();
    let early = EarlyIndex::compile(&index, &words, 0).unwrap();
    let check = |text: &str| {
        let expected = words
            .iter()
            .enumerate()
            .filter_map(|(id, word)| {
                text.find(*word)
                    .map(|start| Hit::new(start, start + word.len(), id))
            })
            .min_by_key(|hit| (hit.start, hit.end, hit.pattern));
        assert_eq!(early.first_in(&index, text), expected);
    };
    let make_text = |hits: &[(usize, &str)]| {
        let mut bytes = vec![b'~'; 4099];
        for &(start, word) in hits {
            bytes[start..start + word.len()].copy_from_slice(word.as_bytes());
        }
        String::from_utf8(bytes).unwrap()
    };
    check(&make_text(&[]));
    // The short "ab" ends at the prefix cut, but "zabxyz" starts earlier.
    check(&make_text(&[(509, "zabxyz")]));
    let overlap = index.max_pattern_len() - 1;
    let step = 1024 - overlap;
    for start in [
        1023,
        1024,
        512 - overlap + step - 1,
        512 - overlap + step,
        4093,
    ] {
        check(&make_text(&[(start, "zabxyz")]));
    }
    check(&make_text(&[
        (510, "zabxyz"),
        (1024, "🙂中"),
        (3000, "needle"),
    ]));
    check(&make_text(&[(1530, "🙂中"), (2500, "abc"), (4096, "中")]));
}

#[test]
fn early_index_restores_seed_and_keeps_containers_for_first() {
    // The scanner uses swapped ordinals, while first priority is lexical.
    let mut words = ["ab", "bc", "zabx", "zz", "zzz"];
    let seed = 2;
    words.swap(0, seed);
    let scanner = Index::build(&words, false).unwrap();
    let early = EarlyIndex::compile(&scanner, &words, seed).unwrap();

    // A contained word suffices for existence, but the container starts first.
    assert_eq!(early.any(&scanner, "zabx"), Some(2));
    assert_eq!(early.first_in(&scanner, "zabx"), Some(Hit::new(0, 4, 0)));
    assert_eq!(early.any(&scanner, "zzz"), Some(3));
    assert_eq!(early.first_in(&scanner, "zzz"), Some(Hit::new(0, 2, 3)));

    for text in ["", "none", "abc", "zabx", "zzz", "🙂zabx bc", "bc zabx"] {
        let expected = words
            .iter()
            .enumerate()
            .filter_map(|(id, word)| {
                text.find(*word)
                    .map(|start| Hit::new(start, start + word.len(), id))
            })
            .min_by_key(|hit| (hit.start, hit.end, hit.pattern));
        assert_eq!(early.first_in(&scanner, text), expected, "{text:?}");
        assert_eq!(
            early.any(&scanner, text).is_some(),
            expected.is_some(),
            "{text:?}"
        );
        if let Some(id) = early.any(&scanner, text) {
            assert!(text.contains(words[id]), "{text:?}");
        }
    }
}

#[test]
fn leftmost_preserves_sorted_ordinals() {
    let mut words = vec![
        "a".to_owned(),
        "abcd".to_owned(),
        "bc".to_owned(),
        "cde".to_owned(),
        "xabc".to_owned(),
        "界".to_owned(),
        "甲界乙".to_owned(),
        "🙂中".to_owned(),
    ];
    words.extend((0..256).map(|i| format!("term{i:03}")));
    words.sort();
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    let index = EarlyIndex::compile(&Index::build(&words, false).unwrap(), &words, 0).unwrap();
    for text in [
        "",
        "none",
        "xabcde",
        "abcd",
        "bcde",
        "term003 term250",
        "🙂甲界乙",
        "🙂中界",
        "é界term255",
    ] {
        let expected = words
            .iter()
            .enumerate()
            .filter_map(|(id, word)| {
                text.find(*word)
                    .map(|start| Hit::new(start, start + word.len(), id))
            })
            .min_by_key(|hit| (hit.start, hit.end, hit.pattern));
        assert_eq!(index.find(text.as_bytes()), expected, "{text:?}");
    }
}

#[test]
fn first_end_proof_includes_nested_and_tied_hits() {
    use super::super::{Bytewise, Charwise};

    let words = [
        "b",
        "abcd",
        "abcde",
        "bc",
        "界",
        "甲界乙",
        "共",
        "甲共",
        "aba",
        "aabaxa",
        "aa",
    ];
    for mut index in [
        Index::Bytewise(Bytewise::build(&words).unwrap()),
        Index::Charwise(Charwise::build(&words, None).unwrap()),
    ] {
        index.prepare_first(&words);
        for id in [0, 4, 6] {
            assert!(!index.first_is_final(id));
        }
        assert!(index.first_is_final(1));
        for left in [
            "",
            "中",
            "ab",
            "a",
            "甲",
            "甲界",
            "aa",
            "🙂".repeat(40).as_str(),
        ] {
            for right in words.into_iter().chain(["", "cde", "乙", "baxa"]) {
                for tail in ["", "末".repeat(50).as_str()] {
                    let text = format!("{left}{right}{tail}");
                    let expected = words
                        .iter()
                        .enumerate()
                        .filter_map(|(id, word)| {
                            text.find(word)
                                .map(|start| Hit::new(start, start + word.len(), id))
                        })
                        .min_by_key(|hit| (hit.start, hit.end, hit.pattern));
                    assert_eq!(index.earliest_pattern(&text), expected, "{text:?}");
                }
            }
        }
    }
}

#[test]
fn automaton_widths_and_earliest_hits_match_reference() {
    let cases: &[(&[&str], bool)] = &[
        (&["ab", "bc", "é"], true),
        (&["abcdef", "bc", "xy", "xyz", "é中", "中"], false),
    ];
    for &(words, equal_width) in cases {
        let index = Index::build(words, false).unwrap();
        assert!(matches!(index, Index::Automaton { .. }));
        assert_eq!(index.equal_width_automaton(), equal_width);
        assert_eq!(
            index.max_pattern_len(),
            words.iter().map(|s| s.len()).max().unwrap()
        );
        for text in ["", "abc", "🙂xxabcdef", "xyz", "🙂é中xyz", "不存在"] {
            let expected = words
                .iter()
                .enumerate()
                .filter_map(|(id, word)| {
                    text.find(*word)
                        .map(|start| Hit::new(start, start + word.len(), id))
                })
                .min_by_key(|hit| (hit.start, hit.end, hit.pattern));
            assert_eq!(index.earliest_pattern(text), expected, "{text:?}");
        }
    }
}
