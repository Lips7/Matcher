//! Differential coverage for an over-budget mixed dictionary, including
//! ASCII before the first non-ASCII scalar and independent batch lanes.
use matcher_rs::{Matcher, RuleId, Transform};

fn keys(hits: &[RuleId]) -> Vec<RuleId> {
    let mut values = hits.to_vec();
    values.sort_unstable();
    values
}

#[test]
fn mixed_literals_agree_with_substring_model() {
    let mut words = ["a", "ab", "abc", "b", "c", "d"]
        .map(str::to_owned)
        .to_vec();
    for i in 0..4096 {
        let first = char::from_u32(0x4e00 + i * 5).unwrap();
        words.push(format!("word{i:04}"));
        words.push(format!("{first}词语"));
    }
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (id, word)| {
            builder.add_expression(id as u32, Transform::NONE, word)
        })
        .build()
        .unwrap();
    let seam = format!("{}😀{} abc", "界".repeat(1365), words.last().unwrap());
    let inputs = [
        "",
        "xyz",
        "word4095",
        "abc😀一词语",
        "一词语",
        "ab",
        "c",
        &seam,
    ];
    for text in inputs {
        let mut expected = Vec::new();
        let mut first = None;
        for (id, word) in words.iter().enumerate() {
            if let Some(start) = text.find(word) {
                expected.push(id as u32);
                let hit = (start, start + word.len(), id as u32);
                first = Some(first.map_or(hit, |prior| hit.min(prior)));
            }
        }
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(keys(&matcher.match_ids(text)), expected);
        assert_eq!(matcher.find(text).map(|h| (h.start, h.end, h.id)), first);
        let any = matcher.find_any(text);
        assert_eq!(any.is_some(), first.is_some());
        if let Some(hit) = any {
            assert!(expected.contains(&hit));
        }
        let mut output = matcher.match_ids("a");
        matcher.match_ids_into(text, &mut output);
        assert_eq!(keys(&output), expected);
        let mut positions = matcher.find_all(text);
        positions.sort_unstable_by_key(|m| m.id);
        assert_eq!(positions.iter().map(|m| m.id).collect::<Vec<_>>(), expected);
        for hit in positions {
            let word = &words[hit.id as usize];
            assert_eq!(&text[hit.range()], word);
            assert_eq!(text.find(word), Some(hit.start));
        }
    }
    let docs = inputs.repeat(4);
    let expected: Vec<_> = docs.iter().map(|t| keys(&matcher.match_ids(t))).collect();
    let check = |batch: Vec<Vec<RuleId>>| {
        assert_eq!(batch.iter().map(|v| keys(v)).collect::<Vec<_>>(), expected);
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| check(matcher.batch_match_ids(&docs)));
        }
    });
    #[cfg(feature = "parallel")]
    {
        check(matcher.par_batch_match_ids(&docs));
        assert_eq!(
            matcher.par_batch_is_match(&docs),
            matcher.batch_is_match(&docs)
        );
        assert_eq!(matcher.par_batch_find(&docs), matcher.batch_find(&docs));
    }
}

#[test]
fn packed_ids_offsets_and_batches() {
    let mut builder = Matcher::builder();
    for i in (0..100_000u32).rev() {
        let id = if i == 99_999 {
            u32::MAX
        } else {
            i * 7_919 % 100_000
        };
        let word = match i {
            0 => "abcdef".to_owned(),
            1 => "bc".to_owned(),
            2 => "abc".to_owned(),
            3 => "😀é".to_owned(),
            _ => format!("词条{i:06}"),
        };
        builder = builder.add_expression(id, Transform::NONE, word);
    }
    let matcher = builder.build().unwrap();
    let text = "zzabcdef abcdef 😀é 词条099999";
    let mut hits = matcher.match_ids(text);
    hits.sort_unstable();
    assert_eq!(hits.to_vec(), vec![0, 7_919, 15_838, 23_757, u32::MAX]);

    assert_eq!(
        matcher.rule(*hits.last().unwrap()).unwrap().text,
        "词条099999"
    );
    let first = matcher.find(text).unwrap();
    assert_eq!((first.id, first.start, first.end), (15_838, 2, 5));
    let docs = [text, "missing", "😀é"];
    assert_eq!(matcher.batch_is_match(&docs), vec![true, false, true]);
    let mut ids = matcher
        .batch_match_ids(&docs)
        .into_iter()
        .map(|hits| {
            let mut ids = hits.into_iter().collect::<Vec<_>>();
            ids.sort_unstable();
            ids
        })
        .collect::<Vec<_>>();
    assert_eq!(ids.remove(0), vec![0, 7_919, 15_838, 23_757, u32::MAX]);
    assert_eq!(ids, vec![Vec::<u32>::new(), vec![23_757]]);
}

#[test]
fn dfa_seed_preserves_original_ids_and_earliest_overlap() {
    let matcher = (0..256)
        .fold(Matcher::builder(), |b, id| {
            b.add_expression(id, Transform::NONE, format!("ab{id}"))
        })
        .add_expression(300, Transform::NONE, "before-ab25-after")
        .add_expression(301, Transform::NONE, "aaa")
        .build()
        .unwrap();
    let text = "猫before-ab25-after aaa";
    let hit = matcher.find(text).unwrap();
    assert_eq!((hit.start, hit.end, hit.id), (3, 20, 300));
    let mut hits = matcher.match_ids(text);
    hits.sort_unstable();
    assert_eq!(
        hits.iter()
            .map(|r| (*r, matcher.rule(*r).unwrap().text))
            .collect::<Vec<_>>(),
        [
            (2, "ab2"),
            (25, "ab25"),
            (300, "before-ab25-after"),
            (301, "aaa")
        ]
    );
}

#[test]
fn raw_and_general_rules_preserve_public_results() {
    use matcher_rs::{MatcherBuilder, RuleKind};

    let raw = |builder: MatcherBuilder<'static>| {
        (0..4096).rev().fold(builder, |b, i| {
            b.add_literal(1000 + i, Transform::NONE, format!("token{i:04}"))
        })
    };
    let general = |b: MatcherBuilder<'static>| {
        b.add_literal(1, Transform::NONE, "gate")
            .add_literal(2, Transform::NONE, "token0007")
            .add_expression(3, Transform::NONE, "token0007")
            .add_expression(4, Transform::NONE, "gate&token0007~veto")
            .add_literal(5, Transform::NORMALIZE, "alpha")
    };
    let raw_only = raw(Matcher::builder()).build().unwrap();
    let general_only = general(Matcher::builder()).build().unwrap();
    let combined = general(raw(Matcher::builder())).build().unwrap();
    let late_veto = format!("gate token0007 {}veto", ".".repeat(8192));
    let docs = [
        "猫token0007 token4095",
        "gate token0007",
        &late_veto,
        "ＡＬＰＨＡ token0007",
        "missing",
        "",
        "gate only",
        "token0007",
        "veto gate token0007",
        "token4095",
        "alpha",
        "nothing here",
    ];
    let mut expected_ids = Vec::new();
    let mut expected_first = Vec::new();
    for doc in docs {
        let mut expected = raw_only.find_all(doc);
        expected.extend(general_only.find_all(doc));
        expected.sort_unstable_by_key(|h| h.id);
        let mut actual = combined.find_all(doc);
        actual.sort_unstable_by_key(|h| h.id);
        assert_eq!(actual, expected);
        let first = expected
            .iter()
            .min_by_key(|h| (h.start, h.end, h.id))
            .copied();
        assert_eq!(combined.find(doc), first);
        assert_eq!(combined.is_match(doc), first.is_some());
        let ids: Vec<_> = expected.iter().map(|h| h.id).collect();
        assert_eq!(keys(&combined.match_ids(doc)), ids);
        if let Some(id) = combined.find_any(doc) {
            assert!(ids.contains(&id));
        } else {
            assert!(ids.is_empty());
        }
        expected_ids.push(ids);
        expected_first.push(first);
    }
    assert_eq!(combined.find(docs[0]).unwrap().id, 2);
    assert!(!expected_ids[2].contains(&4));
    assert_eq!(combined.batch_find(&docs), expected_first);
    assert_eq!(
        combined
            .batch_match_ids(&docs)
            .iter()
            .map(|ids| keys(ids))
            .collect::<Vec<_>>(),
        expected_ids
    );
    for (id, kind, transform, text) in [
        (1, RuleKind::Literal, Transform::NONE, "gate"),
        (2, RuleKind::Literal, Transform::NONE, "token0007"),
        (3, RuleKind::Expression, Transform::NONE, "token0007"),
        (
            4,
            RuleKind::Expression,
            Transform::NONE,
            "gate&token0007~veto",
        ),
        (5, RuleKind::Literal, Transform::NORMALIZE, "alpha"),
        (1007, RuleKind::Literal, Transform::NONE, "token0007"),
    ] {
        let rule = combined.rule(id).unwrap();
        assert_eq!(
            (rule.id, rule.kind, rule.transform, rule.text),
            (id, kind, transform, text)
        );
    }
    #[cfg(feature = "serde")]
    {
        let json = serde_json::to_value(&combined).unwrap();
        let rows = json.as_array().unwrap();
        let ids: Vec<_> = rows.iter().map(|r| r["id"].as_u64().unwrap()).collect();
        assert_eq!(ids, (1..=5).chain(1000..5096).collect::<Vec<_>>());
        assert!(rows[0].get("literal").is_some());
        assert!(rows[2].get("expression").is_some());
        let restored: Matcher = serde_json::from_value(json).unwrap();
        assert_eq!(restored.batch_find(&docs), expected_first);
    }
}

#[test]
fn normalized_proof_can_precede_or_tie_raw_proofs() {
    let matcher = (0..4095)
        .fold(Matcher::builder(), |b, i| {
            b.add_literal(1000 + i, Transform::NONE, format!("token{i:04}"))
        })
        .add_literal(6000, Transform::NONE, "alpha token0007 omega")
        .add_literal(1, Transform::NORMALIZE, "alpha token0007 omega")
        .build()
        .unwrap();
    for (doc, raw_token, raw_phrase) in [
        ("ＡＬＰＨＡ token0007 ＯＭＥＧＡ", true, false),
        ("alpha token0007 omega", true, true),
        ("ＡＬＰＨＡ ＴＯＫＥＮ０００７ ＯＭＥＧＡ", false, false),
    ] {
        let mut expected = vec![(1, 0, doc.len())];
        if raw_token {
            let start = doc.find("token0007").unwrap();
            expected.push((1007, start, start + "token0007".len()));
        }
        if raw_phrase {
            expected.push((6000, 0, doc.len()));
        }
        let mut hits: Vec<_> = matcher
            .find_all(doc)
            .into_iter()
            .map(|h| (h.id, h.start, h.end))
            .collect();
        hits.sort_unstable();
        assert_eq!(hits, expected);
        let first = matcher.find(doc).unwrap();
        assert_eq!((first.id, first.start, first.end), (1, 0, doc.len()));
    }
}

#[test]
fn packed_shared_rules_match_separate_references() {
    for size in [1024u32, 4096] {
        // IDs are sparse and deliberately unrelated to insertion order.
        let raw = || {
            let mut b = Matcher::builder()
                .add_literal(1, Transform::NONE, "gate")
                .add_literal(2, Transform::NONE, "veto")
                .add_literal(3, Transform::NONE, "term")
                .add_literal(4, Transform::NONE, "erm");
            for i in (0..size - 4).rev() {
                b = b.add_literal(
                    100 + (i * 7919 % size) * 7,
                    Transform::NONE,
                    format!("term{i:04}"),
                );
            }
            b
        };
        let mut extra = Vec::new();
        for i in (0..size - 4).step_by(128) {
            let id = 100_000 + (size - i) * 3;
            extra.push((id + 2, format!("term{i:04}"), false));
            extra.push((id + 1, format!("term{i:04}&gate~veto"), true));
        }
        let combined = extra
            .iter()
            .fold(raw(), |b, (id, word, expression)| {
                if *expression {
                    b.add_expression(*id, Transform::NONE, word.as_str())
                } else {
                    b.add_literal(*id, Transform::NONE, word.as_str())
                }
            })
            .build()
            .unwrap();
        let body = raw().build().unwrap();
        let singles: Vec<_> = extra
            .iter()
            .map(|(id, word, expression)| {
                let b = Matcher::builder();
                if *expression {
                    b.add_expression(*id, Transform::NONE, word.as_str())
                } else {
                    b.add_literal(*id, Transform::NONE, word.as_str())
                }
                .build()
                .unwrap()
            })
            .collect();
        let dense = format!(
            "gate {}",
            (0..size - 4)
                .map(|i| format!("term{i:04}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        let late = format!("gate term0000 {}veto", ".".repeat(8192));
        let docs = [
            "🙂gate term0000 term0000",
            "veto gate term0128",
            "term0128 gate",
            "no matches here",
            &dense,
            &late,
            "term0001 term0000 gate",
            "",
        ]
        .repeat(2);
        let mut expected_ids = Vec::new();
        let mut expected_first = Vec::new();
        let mut scratch = Vec::new();
        for &doc in &docs {
            let mut expected = body.find_all(doc);
            expected.extend(singles.iter().filter_map(|m| m.find(doc)));
            expected.sort_unstable_by_key(|h| h.id);
            let ids: Vec<_> = expected.iter().map(|h| h.id).collect();
            let first = expected
                .iter()
                .min_by_key(|h| (h.start, h.end, h.id))
                .copied();
            combined.find_all_into(doc, &mut scratch);
            scratch.sort_unstable_by_key(|h| h.id);
            assert_eq!(scratch, expected);
            assert_eq!(combined.find(doc), first);
            assert_eq!(combined.is_match(doc), first.is_some());
            assert_eq!(keys(&combined.match_ids(doc)), ids);
            assert!(
                combined
                    .find_any(doc)
                    .map_or(ids.is_empty(), |id| ids.contains(&id))
            );
            expected_ids.push(ids);
            expected_first.push(first);
        }
        let mut flat = Vec::new();
        let mut offsets = Vec::new();
        combined.batch_match_ids_into(&docs, &mut flat, &mut offsets);
        assert_eq!(offsets.len(), docs.len() + 1);
        for (i, ids) in expected_ids.iter().enumerate() {
            assert_eq!(keys(&flat[offsets[i]..offsets[i + 1]]), *ids);
        }
        assert_eq!(combined.batch_find(&docs), expected_first);
        #[cfg(feature = "serde")]
        {
            let json = serde_json::to_value(&combined).unwrap();
            let rows = json.as_array().unwrap();
            let ids: Vec<_> = rows.iter().map(|row| row["id"].as_u64().unwrap()).collect();
            assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
            let restored: Matcher = serde_json::from_value(json).unwrap();
            assert_eq!(restored.batch_find(&docs), expected_first);
        }
    }
}
