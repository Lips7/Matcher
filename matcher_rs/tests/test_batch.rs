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
fn large_batches_preserve_order_and_results() {
    let matcher = matcher();
    let texts: Vec<_> = (0..2048)
        .map(|i| match i % 4 {
            0 => "foo bar",
            1 => "BAR",
            2 => "none",
            _ => "中foo bar veto",
        })
        .collect();
    let exists = matcher.batch_is_match(&texts);
    let all = matcher.batch_match_ids(&texts);
    let any = matcher.batch_find_any(&texts);
    let first = matcher.batch_find(&texts);
    for (i, text) in texts.iter().enumerate() {
        assert_eq!(exists[i], matcher.is_match(text));
        assert_eq!(all[i], matcher.match_ids(text));
        assert_eq!(any[i], matcher.find_any(text));
        assert_eq!(first[i], matcher.find(text));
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
        #[cfg(feature = "parallel")]
        {
            assert_eq!(matcher.par_batch_is_match(docs), exists);
            assert_eq!(matcher.par_batch_match_ids(docs), all);
        }
        for (i, text) in docs.iter().enumerate() {
            assert_eq!(exists[i], matcher.is_match(text), "n={n} i={i}");
            assert_eq!(all[i], matcher.match_ids(text), "n={n} i={i}");
        }
    }
}

#[cfg(feature = "parallel")]
#[test]
fn batches_work_in_single_and_multi_worker_pools() {
    for workers in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(workers)
            .build()
            .unwrap();
        pool.install(|| {
            large_batches_preserve_order_and_results();
            independent_documents_preserve_overlaps_and_reset_seen_rules();

            let matcher = matcher();
            let docs: Vec<_> = ["", "foo bar", "BAR", "none", "中foo bar veto"]
                .into_iter()
                .cycle()
                .take(2051)
                .collect();
            for n in [0, 1, 7, 8, 15, 16, 17, 32, docs.len()] {
                let docs = &docs[..n];
                assert_eq!(
                    matcher.par_batch_is_match(docs),
                    matcher.batch_is_match(docs)
                );
                assert_eq!(
                    matcher.par_batch_match_ids(docs),
                    matcher.batch_match_ids(docs)
                );
                assert_eq!(
                    matcher.par_batch_find_any(docs),
                    matcher.batch_find_any(docs)
                );
                assert_eq!(
                    matcher.par_batch_find_all(docs),
                    matcher.batch_find_all(docs)
                );
                assert_eq!(matcher.par_batch_find(docs), matcher.batch_find(docs));
            }
        });
    }
}
