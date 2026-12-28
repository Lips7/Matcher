use matcher_rs::{Matcher, Transform as Pt};

fn matcher() -> Matcher {
    Matcher::builder()
        .add_expression(10, Pt::NONE, "foo&bar~veto")
        .add_expression(20, Pt::NONE, "bar")
        .add_expression(30, Pt::NORMALIZE, "bar")
        .build()
        .unwrap()
}

#[test]
fn empty_batches_are_empty() {
    let matcher = matcher();
    assert!(matcher.batch_is_match(&[]).is_empty());
    assert!(matcher.batch_match_ids(&[]).is_empty());
    assert!(matcher.batch_find_any(&[]).is_empty());
    assert!(matcher.batch_find(&[]).is_empty());
}

#[test]
fn batches_preserve_input_order_and_agree_with_single_queries() {
    let matcher = matcher();
    let texts = [
        "",
        "foo bar",
        "foo bar veto",
        "BAR",
        "foo bar",
        "none",
        "中foo bar",
    ];
    let expected_ids: &[&[u32]] = &[
        &[],
        &[10, 20, 30],
        &[20, 30],
        &[30],
        &[10, 20, 30],
        &[],
        &[10, 20, 30],
    ];
    let exists = matcher.batch_is_match(&texts);
    let all = matcher.batch_match_ids(&texts);
    let any = matcher.batch_find_any(&texts);
    let first = matcher.batch_find(&texts);
    assert_eq!(
        (exists.len(), all.len(), any.len(), first.len()),
        (texts.len(), texts.len(), texts.len(), texts.len())
    );

    for (i, text) in texts.iter().enumerate() {
        let single = matcher.match_ids(text);
        let mut ids: Vec<_> = all[i].to_vec();
        ids.sort_unstable();
        assert_eq!(ids, expected_ids[i], "{text:?}");
        assert_eq!(all[i], single, "{text:?}");
        assert_eq!(exists[i], matcher.is_match(text), "{text:?}");
        assert_eq!(
            any[i].is_some(),
            matcher.find_any(text).is_some(),
            "{text:?}"
        );
        if let Some(hit) = &any[i] {
            assert!(single.contains(hit), "{text:?}");
        }
        assert_eq!(first[i], matcher.find(text), "{text:?}");
        if let Some(hit) = &first[i] {
            assert!(single.contains(&hit.id), "{text:?}");
            assert!(text.get(hit.start..hit.end).is_some(), "{text:?}");
        }
    }
}

#[test]
fn batch_query_variants_agree_with_single_queries() {
    let matcher = matcher();
    let docs: Vec<_> = ["", "foo bar", "BAR", "none", "中foo bar veto"]
        .into_iter()
        .cycle()
        .take(2051)
        .collect();
    for n in [0, 1, 7, 8, 15, 16, 17, 32, 2048, docs.len()] {
        let texts = &docs[..n];
        let exists = matcher.batch_is_match(texts);
        let ids = matcher.batch_match_ids(texts);
        let any = matcher.batch_find_any(texts);
        let first = matcher.batch_find(texts);
        let all = matcher.batch_find_all(texts);
        for (i, text) in texts.iter().enumerate() {
            assert_eq!(exists[i], matcher.is_match(text));
            assert_eq!(ids[i], matcher.match_ids(text));
            assert_eq!(any[i].is_some(), exists[i]);
            if let Some(id) = any[i] {
                assert!(ids[i].contains(&id));
            }
            assert_eq!(first[i], matcher.find(text));
            assert_eq!(all[i], matcher.find_all(text));
        }
    }
}

#[test]
fn independent_documents_preserve_overlaps_and_reset_seen_rules() {
    let mut words: Vec<_> = (0..128).map(|i| format!("P{i:03}")).collect();
    words.extend(["a", "b", "c", "d", "ab", "abc", "bc", "中", "中文", "文"].map(str::to_owned));
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (id, word)| {
            builder.add_expression(id as u32, Pt::NONE, word.as_str())
        })
        .build()
        .unwrap();
    let long = format!("{}中文P127", "~".repeat(4096));
    let dense = "abcd中文P001P002P003abc".repeat(9);
    let inputs = [
        "",
        "abc",
        "P0",
        "01",
        &dense,
        "~~~中文",
        "a",
        "~~P001",
        &long,
        &dense,
        "~~~",
        "中",
        "文",
        "P127",
        "abab",
        "P002",
        "abc",
    ];
    let docs: Vec<_> = inputs.into_iter().cycle().take(2051).collect();
    for n in [7, 8, 9, 15, 16, 17, 31, 32, 33, docs.len()] {
        let docs = &docs[..n];
        let exists = matcher.batch_is_match(docs);
        let all = matcher.batch_match_ids(docs);
        assert_eq!((exists.len(), all.len()), (n, n));
        for (i, text) in docs.iter().enumerate() {
            assert_eq!(exists[i], matcher.is_match(text), "n={n} i={i}");
            assert_eq!(all[i], matcher.match_ids(text), "n={n} i={i}");
        }
    }
}

fn verify_rows(m: &Matcher, docs: &[&str]) {
    let mut ids = m.batch_match_ids(docs);
    let mut hits = m.batch_find_all(docs);
    assert_eq!(ids.len(), docs.len());
    assert_eq!(hits.len(), docs.len());
    for (i, doc) in docs.iter().enumerate() {
        let mut expected = m.find_all(doc);
        expected.sort_unstable_by_key(|hit| hit.id);
        hits[i].sort_unstable_by_key(|hit| hit.id);
        assert_eq!(hits[i], expected, "row {i}");
        ids[i].sort_unstable();
        assert_eq!(
            ids[i],
            expected.iter().map(|hit| hit.id).collect::<Vec<_>>(),
            "row {i}"
        );
    }
}

#[test]
fn batch_scratch_survives_different_dictionaries_and_single_row_fallbacks() {
    let dense = "a0 b1 c2 d3 e4 f5 g6 h7 i8 j9";
    let long = format!("{}{dense}", ".".repeat(4096));
    let mut docs = [dense; 11];
    docs[4] = &long;
    docs[8] = "a0";
    docs[9] = "none";
    for n in [128, 1024, 64, 256] {
        let matcher = (0..n)
            .fold(Matcher::builder(), |b, i| {
                let first = char::from(b'a' + (i % 26) as u8);
                b.add_literal(n - i, Pt::NONE, format!("{first}{i}"))
            })
            .build()
            .unwrap();
        verify_rows(&matcher, &docs);
        assert_eq!(matcher.match_ids(dense).len(), 10);
        verify_rows(&matcher, &docs);
    }
}

#[test]
fn single_rule_collects_once_across_overlaps_and_views() {
    let docs = [
        "",
        "aaa",
        "aa",
        "Ａ-ＡＡ",
        "ＡＡ aaa",
        "aaa veto",
        "miss",
        "ＡＡ",
        "猫aaa",
    ];
    for (flags, rule) in [
        (Pt::NONE, "aa"),
        (Pt::NORMALIZE | Pt::DELETE, "aa|aaa"),
        (Pt::NORMALIZE | Pt::DELETE, "aa{2,}~veto"),
    ] {
        let matcher = Matcher::builder()
            .add_expression(u32::MAX, flags, rule)
            .build()
            .unwrap();
        for n in [0, 1, 7, docs.len()] {
            let rows = &docs[..n];
            verify_rows(&matcher, rows);
            assert_eq!(
                matcher.batch_match_ids(rows),
                rows.iter()
                    .map(|doc| matcher.match_ids(doc))
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn row_isolation() {
    let m = Matcher::builder()
        .add_expression(1, Pt::NONE, "abc")
        .add_expression(2, Pt::NONE, "猫犬")
        .build()
        .unwrap();
    verify_rows(&m, &["", "ab", "", "c", "猫", "犬", "abc", "abc", ""]);
    verify_rows(&m, &[]);
}

#[test]
fn transformed_rules_and_positions() {
    let m = Matcher::builder()
        .add_expression(1, Pt::DELETE | Pt::NORMALIZE, "ab&cd|ef~veto")
        .add_expression(2, Pt::NORMALIZE, "aa{2,}&bad{0,1}")
        .add_expression(7, Pt::NONE, "ab")
        .add_expression(10, Pt::NORMALIZE, "ab")
        .add_expression(8, Pt::NORMALIZE, "ae")
        .add_expression(9, Pt::NONE, r"\bcat\b")
        .build()
        .unwrap();
    verify_rows(
        &m,
        &[
            "",
            "a-b c-d",
            "a-b c-d veto",
            "aaaa bad",
            "aaaa bad bad",
            "🙂Æ AB",
            "ab",
            "cat",
            "cats",
            "中cat!",
            "a",
            "b",
            "cd",
        ],
    );
}

#[test]
fn mixed_lengths_and_lane_refills() {
    let mut b = Matcher::builder();
    for i in 0..256 {
        b = b.add_expression(i, Pt::NONE, format!("P{i:03}"));
    }
    let m = b
        .add_expression(300, Pt::NONE, "中文")
        .add_expression(301, Pt::NONE, "文")
        .build()
        .unwrap();
    let late = format!("{}中文P255", "~".repeat(8192));
    let dense = "中文P001P002P003P004P005P006P007P008P009P001".repeat(64);
    let pattern = [
        "", "P0", "01", "P001", "中文", &late, "nothing", &dense, "文",
    ];
    let docs: Vec<_> = pattern.into_iter().cycle().take(137).collect();
    for n in [7, 8, 9, 16, 17, 32, 33, 65, 137] {
        verify_rows(&m, &docs[..n]);
    }
}

#[test]
fn reusable_batches_replace_results_and_keep_retained_capacity() {
    let packed = (0..128)
        .fold(Matcher::builder(), |b, i| {
            b.add_literal(i, Pt::NONE, format!("term{i:03}"))
        })
        .add_literal(128, Pt::NONE, "a")
        .add_literal(129, Pt::NONE, "b")
        .add_literal(130, Pt::NONE, "c")
        .add_literal(131, Pt::NONE, "d")
        .build()
        .unwrap();
    let single = Matcher::builder()
        .add_literal(u32::MAX, Pt::NORMALIZE, "bar")
        .build()
        .unwrap();
    let long = format!("{}term101 bar", "猫".repeat(2000));
    let docs = [
        "term009 term108",
        "term102",
        "term007",
        "term127",
        "BAR",
        "foo bar",
        "foo bar veto",
        &long,
        "",
        "term007",
        "term007",
    ];
    let mut ids = vec![Vec::with_capacity(16)];
    let mut hits = vec![Vec::with_capacity(16)];
    for m in [&packed, &matcher(), &single] {
        for chunk in [
            &docs[..],
            &docs[3..],
            &docs[..1],
            &docs[..7],
            &docs[..],
            &[""; 11],
            &docs[..0],
        ] {
            let old_ids = ids.first().map_or(0, Vec::capacity);
            let old_hits = hits.first().map_or(0, Vec::capacity);
            m.batch_match_ids_into(chunk, &mut ids);
            m.batch_find_all_into(chunk, &mut hits);
            assert_eq!(ids.len(), chunk.len());
            assert_eq!(hits.len(), chunk.len());
            if !chunk.is_empty() {
                assert!(ids[0].capacity() >= old_ids);
                assert!(hits[0].capacity() >= old_hits);
            }
            for (i, doc) in chunk.iter().enumerate() {
                let mut expected = m.find_all(doc);
                expected.sort_unstable_by_key(|v| v.id);
                hits[i].sort_unstable_by_key(|v| v.id);
                ids[i].sort_unstable();
                assert_eq!(hits[i], expected);
                assert!(ids[i].iter().copied().eq(expected.iter().map(|v| v.id)));
            }
        }
    }
}
