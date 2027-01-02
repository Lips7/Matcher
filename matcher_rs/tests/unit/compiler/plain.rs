use std::{borrow::Cow, sync::Arc};

use super::*;
use crate::{Matcher, compiler::Compiled};

#[test]
fn mixed_alphabet_auxiliary_index_matches_first_byte_offsets() {
    let mut words: Vec<String> = ["abc", "abcdef", "bc", "cde", "xyz", "pqr", "uvw", "klm"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    // Distinct CJK initials make the full byte DFA exceed the transition
    // budget while keeping the ASCII subindex small.
    words.extend(
        (0x4e00..=0x9fff)
            .filter_map(char::from_u32)
            .map(|c| c.to_string()),
    );
    let mut builder = Matcher::builder();
    for (id, word) in words.iter().enumerate() {
        builder = builder.add_literal(id as u32, Transform::NONE, word.as_str());
    }
    let matcher = builder.build().unwrap();
    assert!(matches!(
        matcher.compiled.plain_rules().unwrap().scan,
        PlainIndex::Search { ascii: Some(_), .. }
    ));

    let texts = [
        String::new(),
        "😀一abcdef二bc🙂abc".to_owned(),
        format!(
            "🙂{}中{}😀{}一abcdef",
            "abcdef ".repeat(700),
            "xyz ".repeat(1200),
            "q".repeat(4097)
        ),
        format!("{}😀{}中abcdef", "x".repeat(4095), "abcdefbc".repeat(700)),
        format!("中{}文{}尾", "a".repeat(4097), "abc".repeat(3000)),
    ];
    for text in &texts {
        let expected: Vec<_> = words
            .iter()
            .enumerate()
            .filter_map(|(id, word)| {
                text.find(word)
                    .map(|start| (id as u32, start, start + word.len()))
            })
            .collect();
        let mut ids = matcher.match_ids(text).to_vec();
        ids.sort_unstable();
        assert_eq!(
            ids,
            expected.iter().map(|&(id, _, _)| id).collect::<Vec<_>>()
        );
        let mut positions: Vec<_> = matcher
            .find_all(text)
            .into_iter()
            .map(|hit| (hit.id, hit.start, hit.end))
            .collect();
        positions.sort_unstable();
        assert_eq!(positions, expected);
    }
}

fn specs() -> Vec<RuleSpec<'static>> {
    (0..16_384u32)
        .rev()
        .map(|id| RuleSpec {
            kind: crate::RuleKind::Expression,
            transform: Transform::NONE,
            id,
            text: match id {
                37 => "abcdef".into(),
                2 => "bc".into(),
                910 => "abc".into(),
                _ => format!("word-{id:05}").into(),
            },
        })
        .collect()
}

#[test]
fn id_lookup_preserves_sparse_ids_in_both_stores() {
    for general in [false, true] {
        let specs = [
            (u32::MAX, Transform::NONE, "z"),
            (7, Transform::NONE, "a"),
            (1, Transform::NONE, "m"),
            (42, Transform::NONE, "b"),
        ]
        .into_iter()
        .map(|(id, transform, expression)| RuleSpec {
            kind: crate::RuleKind::Expression,
            id,
            transform: if general && id == 7 {
                Transform::NORMALIZE
            } else {
                transform
            },
            text: expression.into(),
        })
        .collect();
        let compiled = Compiled::build(specs).unwrap();
        for (id, expression) in [(1, "m"), (7, "a"), (42, "b"), (u32::MAX, "z")] {
            assert_eq!(compiled.rule(id).unwrap().text, expression);
        }
        assert!(compiled.rule(2).is_none());
        assert_eq!(
            compiled.rules().map(|r| r.id).collect::<Vec<_>>(),
            [1, 7, 42, u32::MAX]
        );
    }
}

#[test]
fn packed_capacity_checks_the_total_before_index_construction() {
    let word = "a".repeat(1 << 20);
    let specs: Vec<_> = (0..4096)
        .map(|id| RuleSpec {
            kind: crate::RuleKind::Expression,
            transform: Transform::NONE,
            id,
            text: Cow::Borrowed(&word),
        })
        .collect();
    assert_eq!(PackedRules::text_bytes(&specs[..4095]), Some(4095 << 20));
    assert_eq!(PackedRules::text_bytes(&specs), None);
}

#[test]
fn mixed_dictionary_preserves_pattern_ids_and_overlaps() {
    let mut words = ["ab", "abc", "bc", "de", "fg", "hi", "中文", "文"]
        .map(str::to_owned)
        .to_vec();
    words.extend((0..2048).map(|i| {
        let c = char::from_u32(0x4e00 + i).unwrap();
        format!("{c}测试词条")
    }));
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_expression(3 + 7 * i as u32, Transform::NONE, word)
        })
        .build()
        .unwrap();
    assert!(matcher.compiled.plain_rules().is_some());
    let seam = format!("{}abc中文{}", "x".repeat(8191), "abc".repeat(3000));
    let docs = [
        "",
        "abc",
        "文",
        "中文",
        "de",
        "一测试词条",
        "hi",
        "miss",
        &seam,
    ];
    let batch = matcher.batch_match_ids(&docs);
    for (text, results) in docs.into_iter().zip(batch) {
        let expected: Vec<_> = words
            .iter()
            .enumerate()
            .filter(|(_, word)| text.contains(word.as_str()))
            .map(|(i, _)| 3 + 7 * i as u32)
            .collect();
        for found in [results, matcher.match_ids(text)] {
            let mut ids: Vec<_> = found.into_iter().collect();
            ids.sort_unstable();
            assert_eq!(ids, expected);
        }
    }
    let first = matcher.find(&seam).unwrap();
    assert_eq!((first.start, first.end, first.id), (8191, 8193, 3));
}

#[test]
fn direct_queries_agree_with_general_compilation() {
    let direct = Compiled::build(specs()).unwrap();
    assert!(direct.plain_rules().is_some());
    let mut general_specs = specs();
    // Equivalent alternative forces the general compiler.
    general_specs.iter_mut().find(|s| s.id == 37).unwrap().text = "abcdef|abcdef".into();
    let general = Compiled::build(general_specs).unwrap();
    assert!(general.plain_rules().is_none());
    let direct = Matcher {
        compiled: Arc::new(direct),
    };
    let general = Matcher {
        compiled: Arc::new(general),
    };
    for text in ["nothing", "zzabcdef word-04095", "bc abc", "😀word-00003"] {
        let ids = |matcher: &Matcher| {
            let mut ids = matcher.match_ids(text);
            ids.sort_unstable();
            ids
        };
        assert_eq!(ids(&direct), ids(&general));
        assert_eq!(direct.is_match(text), general.is_match(text));
        assert_eq!(
            direct.find_any(text).is_some(),
            general.find_any(text).is_some()
        );
        let first = |matcher: &Matcher| matcher.find(text).map(|h| (h.id, h.start, h.end));
        assert_eq!(first(&direct), first(&general));
        let mut positions: Vec<_> = direct.find_all(text).into_iter().map(|h| h.id).collect();
        positions.sort_unstable();
        assert_eq!(positions, ids(&general));
    }
    let docs = ["abc", "word-00003", "nothing"];
    assert_eq!(direct.batch_is_match(&docs), general.batch_is_match(&docs));
    let batch_ids = |matcher: &Matcher| {
        matcher
            .batch_match_ids(&docs)
            .into_iter()
            .map(|hits| {
                let mut ids = hits.into_iter().collect::<Vec<_>>();
                ids.sort_unstable();
                ids
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(batch_ids(&direct), batch_ids(&general));
}

#[test]
fn duplicates_keep_first_and_only_covered_syntax_can_be_packed() {
    let mut duplicate = specs();
    duplicate.push(RuleSpec {
        kind: crate::RuleKind::Expression,
        transform: Transform::NONE,
        id: 0,
        text: "replacement".into(),
    });
    let compiled = Compiled::build(duplicate).unwrap();
    assert_ne!(compiled.rule(0).unwrap().text, "replacement");
    for (expression, packed) in [
        ("abc|def", false),
        ("abc&def", false),
        ("abc~def", true),
        (r"\babc", true),
        (r"abc\b", true),
        ("", false),
    ] {
        let mut words = specs();
        words[0].text = expression.into();
        assert_eq!(
            try_build(&mut words).unwrap().is_some(),
            packed,
            "{expression}"
        );
    }
    let mut same_literal = specs();
    same_literal[0].text = same_literal[1].text.clone();
    assert!(try_build(&mut same_literal).unwrap().is_some());
}

#[test]
fn rejected_packing_restores_id_order_before_general_compilation() {
    for (count, suffix) in [
        (3, &["z", "a", "z"][..]), // Duplicate beyond the exception budget.
        (128, &["a|b", "a&b", "a|missing"]), // Rejected after moving a derived rule.
        (511, &["a|b"]),           // One covered remainder needs at least 512 rules.
        (512, &["a|b"]),
    ] {
        let words: Vec<_> = (0..count - suffix.len())
            .map(|i| match i {
                0 => "b".to_owned(),
                1 => "a".to_owned(),
                _ => format!("key{i}"),
            })
            .chain(suffix.iter().map(|s| s.to_string()))
            .collect();
        let mut specs: Vec<_> = words
            .iter()
            .enumerate()
            .map(|(i, word)| RuleSpec {
                id: 3 * i as u32 + 7,
                kind: RuleKind::Expression,
                transform: Transform::NONE,
                text: Cow::Borrowed(word),
            })
            .collect();
        let packed = try_build(&mut specs).unwrap();
        if count == 512 {
            assert!(packed.unwrap().covered);
            continue;
        }
        assert!(packed.is_none());
        assert_eq!(specs.len(), count);
        for (i, spec) in specs.iter().enumerate() {
            assert_eq!(spec.id, 3 * i as u32 + 7);
            assert_eq!(spec.text, words[i]);
        }
    }
}

#[test]
fn packed_words_preserve_every_utf8_boundary() {
    let mut specs: Vec<_> = [
        (91, "🙂"),
        (2, "é中"),
        (u32::MAX, "a\0b"),
        (7, "中"),
        (400, "é🙂"),
        (13, "\0"),
        (29, "中🙂"),
    ]
    .into_iter()
    .map(|(id, word)| RuleSpec {
        kind: crate::RuleKind::Expression,
        transform: Transform::NONE,
        id,
        text: Cow::Borrowed(word),
    })
    .collect();
    specs.sort_unstable_by(|a, b| a.text.cmp(&b.text));
    let bytes = PackedRules::text_bytes(&specs).unwrap();
    let packed = PackedRules::new(&mut specs, bytes, None, false, Vec::new()).unwrap();
    for (index, spec) in specs.iter().enumerate() {
        let hit = packed.id(index);
        assert_eq!(hit, spec.id);
        assert_eq!(packed.rule(index).text, spec.text);
    }
}

#[test]
fn literal_kind_survives_packing() {
    let matcher = Matcher::builder()
        .add_literal(1, Transform::NONE, "a&b")
        .add_expression(2, Transform::NONE, "other")
        .build()
        .unwrap();
    assert!(matcher.compiled.plain_rules().is_some());
    assert_eq!(matcher.rule(1).unwrap().text, "a&b");
    assert_eq!(matcher.match_ids("a&b").to_vec(), vec![1]);
    assert!(!matcher.is_match("a"));

    let duplicate = Matcher::builder()
        .add_literal(1, Transform::NONE, "other")
        .add_expression(2, Transform::NONE, "other")
        .build()
        .unwrap();
    assert!(duplicate.compiled.plain_rules().is_none());
    let mut ids = duplicate.match_ids("other").to_vec();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn small_raw_dictionaries_preserve_unicode_and_overlaps() {
    let specs = || {
        [(7, "東京駅"), (2, "京"), (4, "東京"), (9, "駅")]
            .into_iter()
            .map(|(id, word)| RuleSpec {
                kind: crate::RuleKind::Expression,
                transform: Transform::NONE,
                id,
                text: Cow::Borrowed(word),
            })
            .collect::<Vec<_>>()
    };
    let compiled = Compiled::build(specs()).unwrap();
    assert!(compiled.plain_rules().is_some());
    let matcher = Matcher {
        compiled: Arc::new(compiled),
    };
    let mut ids: Vec<_> = matcher.match_ids("😀東京駅東京");
    ids.sort_unstable();
    assert_eq!(ids, [2, 4, 7, 9]);
    let first = matcher.find("😀東京駅東京").unwrap();
    assert_eq!((first.id, first.start..first.end), (4, 4..10));

    let mut duplicates = specs();
    duplicates[1].text = Cow::Borrowed("東京");
    let compiled = Compiled::build(duplicates).unwrap();
    assert!(compiled.plain_rules().is_none());
    let matcher = Matcher {
        compiled: Arc::new(compiled),
    };
    let mut ids: Vec<_> = matcher.match_ids("東京");
    ids.sort_unstable();
    assert_eq!(ids, [2, 4]);
}

#[test]
fn covered_remainder_requires_lower_id_raw_terms() {
    let build = |expression_id, expression| {
        let builder = (0..4095).fold(
            Matcher::builder().add_literal(2, Transform::NONE, "gate"),
            |b, i| b.add_literal(1000 + i, Transform::NONE, format!("token{i:04}")),
        );
        builder
            .add_expression(expression_id, Transform::NONE, expression)
            .build()
            .unwrap()
    };
    let covered = build(6000, "gate&token0007~veto");
    let packed = covered.compiled.plain_rules().unwrap();
    assert!(packed.covered && packed.remainder.is_some());
    let text = "gate token0007";
    let mut ids = vec![u32::MAX];
    covered.compiled.append_match_ids(text, &mut ids);
    assert_eq!(ids.remove(0), u32::MAX);
    ids.sort_unstable();
    assert_eq!(ids, [2, 1007, 6000]);
    let mut hits = vec![crate::Match {
        id: u32::MAX,
        start: 9,
        end: 10,
    }];
    covered.compiled.append_find_all(text, &mut hits);
    assert_eq!(hits.remove(0).id, u32::MAX);
    hits.sort_by_key(|hit| hit.id);
    assert_eq!(
        hits.iter()
            .map(|hit| (hit.id, hit.start, hit.end))
            .collect::<Vec<_>>(),
        [(2, 0, 4), (1007, 5, 14), (6000, 0, 14)]
    );
    // A lower-ID expression can win an equal-span tie, so it must fall back.
    let competing = build(1, "gate~veto");
    assert!(competing.compiled.plain_rules().is_none());
    assert_eq!(competing.find("gate token0007").unwrap().id, 1);
}

#[test]
fn derived_and_normalized_rules_share_a_packed_dictionary() {
    let matcher = (0..128)
        .fold(Matcher::builder(), |b, i| {
            b.add_literal(100 + i, Transform::NONE, format!("word{i:03}"))
        })
        .add_literal(1, Transform::NORMALIZE, "word000")
        .add_expression(301, Transform::NONE, "word000&word001~word002")
        .add_literal(302, Transform::NONE, "word001")
        .build()
        .unwrap();
    let packed = matcher.compiled.plain_rules().unwrap();
    assert_eq!(packed.derived.len(), 2);
    assert!(!packed.covered);
    assert_eq!(packed.remainder.as_ref().unwrap().rules.len(), 1);
    assert_eq!(matcher.rule(301).unwrap().text, "word000&word001~word002");
    assert_eq!(matcher.rule(1).unwrap().transform, Transform::NORMALIZE);
    let docs = [
        "word000 word001",
        "ＷＯＲＤ０００",
        "word001 word000 word002",
    ];
    let mut ids = matcher.batch_match_ids(&docs);
    for row in &mut ids {
        row.sort_unstable();
    }
    assert_eq!(
        ids,
        [
            vec![1, 100, 101, 301, 302],
            vec![1],
            vec![1, 100, 101, 102, 302]
        ]
    );
    assert_eq!(matcher.find(docs[0]).unwrap().id, 1);
    let proof = matcher
        .find_all(docs[0])
        .into_iter()
        .find(|m| m.id == 301)
        .unwrap();
    assert_eq!(proof.range(), 0..docs[0].len());
    let mut ids = vec![u32::MAX];
    matcher.compiled.append_match_ids(docs[1], &mut ids);
    assert_eq!(ids, [u32::MAX, 1]);
    let mut hits = vec![crate::Match {
        id: u32::MAX,
        start: 9,
        end: 10,
    }];
    matcher.compiled.append_find_all(docs[1], &mut hits);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, u32::MAX);
    assert_eq!(
        (hits[1].id, hits[1].start, hits[1].end),
        (1, 0, docs[1].len())
    );
}

#[test]
fn packed_rows_release_scratch_before_collecting_folded_aliases() {
    let matcher = (0..128)
        .fold(Matcher::builder(), |b, i| {
            b.add_literal(100 + i, Transform::NONE, format!("key{i:03}"))
        })
        .add_literal(1, Transform::NORMALIZE, "KEY000")
        .add_literal(2, Transform::NORMALIZE, "fox")
        .add_literal(300, Transform::NORMALIZE, "key000")
        .build()
        .unwrap();
    #[cfg(feature = "serde")]
    let matcher = {
        let json = serde_json::to_string(&matcher).unwrap();
        let restored: Matcher = serde_json::from_str(&json).unwrap();
        assert!(matcher.compiled.rules().eq(restored.compiled.rules()));
        restored
    };
    let packed = matcher.compiled.plain_rules().unwrap();
    assert_eq!(packed.competing().unwrap().rules.len(), 3);

    // Expected proofs in ID order, with byte offsets in the original row.
    let long = format!("FOX key000{}", ".".repeat(crate::search::MIN_BLOCK_BYTES));
    let cases = [
        ("", vec![]),
        ("missing", vec![]),
        ("key127", vec![(227, 0, 6)]),
        ("key000", vec![(1, 0, 6), (100, 0, 6), (300, 0, 6)]),
        ("ＫＥＹ０００", vec![(1, 0, 18), (300, 0, 18)]),
        ("猫FOX", vec![(2, 3, 6)]),
        ("KEY000 key000", vec![(1, 0, 6), (100, 7, 13), (300, 0, 6)]),
        (
            &long[..],
            vec![(1, 4, 10), (2, 0, 3), (100, 4, 10), (300, 4, 10)],
        ),
    ];
    let docs = cases.each_ref().map(|&(text, _)| text);
    let mut ids = matcher.batch_match_ids(&["key000"; 9]);
    let mut hits = matcher.batch_find_all(&["key000"; 9]);
    matcher.batch_match_ids_into(&docs, &mut ids);
    matcher.batch_find_all_into(&docs, &mut hits);
    let exists = matcher.batch_is_match(&docs);
    let any = matcher.batch_find_any(&docs);
    let first = matcher.batch_find(&docs);
    assert_eq!((ids.len(), hits.len()), (docs.len(), docs.len()));
    for (i, (_, row)) in cases.into_iter().enumerate() {
        let expected: Vec<_> = row
            .into_iter()
            .map(|(id, start, end)| crate::Match { id, start, end })
            .collect();
        ids[i].sort_unstable();
        hits[i].sort_unstable_by_key(|h| h.id);
        assert_eq!(hits[i], expected);
        assert!(ids[i].iter().copied().eq(expected.iter().map(|h| h.id)));
        assert_eq!(exists[i], !expected.is_empty());
        assert!(any[i].map_or(expected.is_empty(), |id| ids[i].contains(&id)));
        assert_eq!(
            first[i],
            expected.into_iter().min_by_key(|h| (h.start, h.end, h.id))
        );
    }
}

#[test]
fn derived_terms_keep_sorted_dfa_ordinals() {
    let longest = "a-very-long-unique-pattern";
    let matcher = (0..1021)
        .fold(
            Matcher::builder()
                .add_literal(1, Transform::NONE, "a")
                .add_literal(2, Transform::NONE, longest)
                .add_literal(3, Transform::NONE, "veto"),
            |b, i| b.add_literal(100 + i, Transform::NONE, format!("b{i:04}")),
        )
        .add_literal(9000, Transform::NONE, "a")
        .add_literal(9001, Transform::NONE, longest)
        .add_expression(9002, Transform::NONE, "a&b0001~veto")
        .build()
        .unwrap();
    let packed = matcher.compiled.plain_rules().unwrap();
    assert!(matches!(packed.scan, PlainIndex::Search { .. }));
    assert_eq!(packed.id(0), 1);
    assert_eq!(packed.derived.len(), 3);
    assert!(packed.remainder.is_none());
    let text = format!("xx {longest} b0001");
    let mut hits: Vec<_> = matcher
        .find_all(&text)
        .into_iter()
        .map(|h| (h.id, h.start, h.end))
        .collect();
    hits.sort_unstable();
    assert_eq!(
        hits,
        [
            (1, 3, 4),
            (2, 3, 3 + longest.len()),
            (101, 4 + longest.len(), text.len()),
            (9000, 3, 4),
            (9001, 3, 3 + longest.len()),
            (9002, 3, text.len()),
        ]
    );
    assert!(!matcher.match_ids("a b0001 veto").contains(&9002));
    assert_eq!(matcher.rule(9001).unwrap().text, longest);
    assert_eq!(matcher.rule(9002).unwrap().text, "a&b0001~veto");

    for (raw_count, duplicates, packed_expected) in [
        (126, 1, false),
        (127, 1, true),
        (128, 32, true),
        (128, 33, false),
    ] {
        let base = (0..raw_count).fold(Matcher::builder(), |b, i| {
            b.add_literal(i, Transform::NONE, format!("x{i:04}"))
        });
        let small = (0..duplicates)
            .fold(base, |b, i| {
                b.add_literal(1000 + i, Transform::NONE, "x0000")
            })
            .build()
            .unwrap();
        assert_eq!(small.compiled.plain_rules().is_some(), packed_expected);
    }
}

#[test]
fn packed_rule_order_handles_offset_and_sparse_ids() {
    for ids in [[7, 8, 9], [0, 42, u32::MAX]] {
        let matcher = Matcher::builder()
            .add_literal(ids[2], Transform::NONE, "beta")
            .add_literal(ids[0], Transform::NONE, "gamma")
            .add_literal(ids[1], Transform::NONE, "alpha")
            .build()
            .unwrap();
        assert!(matcher.compiled.plain_rules().is_some());
        assert_eq!(
            matcher.compiled.rules().map(|r| r.id).collect::<Vec<_>>(),
            ids
        );
        for (id, word) in ids.into_iter().zip(["gamma", "alpha", "beta"]) {
            assert_eq!(matcher.rule(id).unwrap().text, word);
            assert_eq!(matcher.match_ids(word).as_slice(), &[id]);
        }
    }
}

#[test]
fn complete_scalar_scans_preserve_offsets_and_skip_derived_tables() {
    let mut words = vec![
        "אבב".to_owned(),
        "בב".to_owned(),
        "ΣΣ".to_owned(),
        "ББ".to_owned(),
    ];
    words.extend((0..132).map(|i| {
        let a = char::from_u32(0x5d0 + i % 22).unwrap();
        let b = char::from_u32(0x5d0 + i / 22).unwrap();
        format!("{a}{b}{a}{b}")
    }));
    let direct = || {
        words
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |builder, (i, word)| {
                builder.add_literal(100 + i as u32, Transform::NONE, word.as_str())
            })
    };
    let matcher = direct().build().unwrap();
    let derived = direct()
        .add_expression(900, Transform::NONE, "אבב&ΣΣ")
        .build()
        .unwrap();
    let has_table = |m: &Matcher| {
        let packed = m.compiled.plain_rules().unwrap();
        let PlainIndex::Search { index, full, .. } = &packed.scan else {
            panic!()
        };
        assert!(matches!(**index, Index::Charwise(_)));
        full.is_some()
    };
    assert!(has_table(&matcher));
    assert!(!has_table(&derived));
    for len in [255, 256, 257, 4095, 4096, 4097] {
        let tail = "אבב🙂ΣΣ ББ אבב";
        let width = len - tail.len();
        let text = format!("{}{}{tail}", "雨".repeat(width / 3), " ".repeat(width % 3));
        assert_eq!(text.len(), len);
        let expected = words
            .iter()
            .enumerate()
            .filter_map(|(i, word)| {
                text.find(word)
                    .map(|at| (100 + i as u32, at..at + word.len()))
            })
            .collect::<Vec<_>>();
        let mut hits = matcher
            .find_all(&text)
            .into_iter()
            .map(|m| (m.id, m.range()))
            .collect::<Vec<_>>();
        hits.sort_unstable_by_key(|h| h.0);
        assert_eq!(hits, expected);
        let mut ids = matcher.match_ids(&text);
        ids.sort_unstable();
        assert!(ids.into_iter().eq(expected.into_iter().map(|h| h.0)));
        assert_eq!(
            matcher.find(&text).unwrap().range(),
            width..width + "אבב".len()
        );
        assert!(derived.match_ids(&text).contains(&900));
    }
}
