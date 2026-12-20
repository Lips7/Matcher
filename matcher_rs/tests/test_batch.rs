use matcher_rs::{ProcessType as Pt, SimpleMatcher};

fn matcher() -> SimpleMatcher {
    SimpleMatcher::builder()
        .add_word(Pt::NONE, 10, "foo&bar~veto")
        .add_word(Pt::NONE, 20, "bar")
        .add_word(Pt::NORMALIZE, 30, "bar")
        .build()
        .unwrap()
}

#[test]
fn empty_batches_are_empty() {
    let matcher = matcher();
    assert!(matcher.batch_is_match(&[]).is_empty());
    assert!(matcher.batch_process(&[]).is_empty());
    assert!(matcher.batch_find_match(&[]).is_empty());
    assert!(matcher.batch_find_first_match(&[]).is_empty());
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
    let all = matcher.batch_process(&texts);
    let any = matcher.batch_find_match(&texts);
    let first = matcher.batch_find_first_match(&texts);
    assert_eq!(
        (exists.len(), all.len(), any.len(), first.len()),
        (texts.len(), texts.len(), texts.len(), texts.len())
    );

    for (i, text) in texts.iter().enumerate() {
        let single = matcher.process(text);
        let mut ids: Vec<_> = all[i].iter().map(|hit| hit.word_id).collect();
        ids.sort_unstable();
        assert_eq!(ids, expected_ids[i], "{text:?}");
        assert_eq!(all[i], single, "{text:?}");
        assert_eq!(exists[i], matcher.is_match(text), "{text:?}");
        assert_eq!(
            any[i].is_some(),
            matcher.find_match(text).is_some(),
            "{text:?}"
        );
        if let Some(hit) = &any[i] {
            assert!(single.contains(hit), "{text:?}");
        }
        assert_eq!(first[i], matcher.find_first_match(text), "{text:?}");
        if let Some(hit) = &first[i] {
            assert!(single.contains(&hit.result), "{text:?}");
            assert!(text.get(hit.start..hit.end).is_some(), "{text:?}");
        }
    }
}

#[test]
fn large_batches_preserve_order_and_borrowed_results() {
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
    let all = matcher.batch_process(&texts);
    let any = matcher.batch_find_match(&texts);
    let first = matcher.batch_find_first_match(&texts);
    for (i, text) in texts.iter().enumerate() {
        assert_eq!(exists[i], matcher.is_match(text));
        assert_eq!(all[i], matcher.process(text));
        assert_eq!(any[i], matcher.find_match(text));
        assert_eq!(first[i], matcher.find_first_match(text));
    }
}

#[test]
fn batches_cannot_bypass_the_callback_guard() {
    let matcher = matcher();
    let texts = vec!["foo bar with enough text to select parallel execution"; 2048];
    let panic = std::panic::catch_unwind(|| {
        matcher.for_each_match("foo bar", |_| {
            matcher.batch_is_match(&texts);
            false
        });
    });
    assert!(panic.is_err());
    assert!(matcher.is_match("foo bar"));
}

#[test]
fn independent_documents_preserve_overlaps_and_reset_seen_rules() {
    let mut words: Vec<_> = (0..128).map(|i| format!("P{i:03}")).collect();
    words.extend(["a", "b", "c", "d", "ab", "abc", "bc", "中", "中文", "文"].map(str::to_owned));
    let matcher = words
        .iter()
        .enumerate()
        .fold(SimpleMatcher::builder(), |builder, (id, word)| {
            builder.add_word(Pt::NONE, id as u32, word.as_str())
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
        let all = matcher.batch_process(docs);
        assert_eq!((exists.len(), all.len()), (n, n));
        #[cfg(feature = "parallel")]
        {
            assert_eq!(matcher.par_batch_is_match(docs), exists);
            assert_eq!(matcher.par_batch_process(docs), all);
        }
        for (i, text) in docs.iter().enumerate() {
            assert_eq!(exists[i], matcher.is_match(text), "n={n} i={i}");
            assert_eq!(all[i], matcher.process(text), "n={n} i={i}");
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
            large_batches_preserve_order_and_borrowed_results();
            independent_documents_preserve_overlaps_and_reset_seen_rules();
            batches_cannot_bypass_the_callback_guard();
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
                assert_eq!(matcher.par_batch_process(docs), matcher.batch_process(docs));
                assert_eq!(
                    matcher.par_batch_find_match(docs),
                    matcher.batch_find_match(docs)
                );
                assert_eq!(
                    matcher.par_batch_find_first_match(docs),
                    matcher.batch_find_first_match(docs)
                );
            }
        });
    }
}

#[test]
fn batch_callback_reentrancy_preserves_empty_inputs() {
    let matcher = matcher();
    let reject = |f: &dyn Fn()| {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                matcher.for_each_match("foo bar", |_| {
                    f();
                    false
                });
            }))
            .is_err()
        );
    };
    reject(&|| {
        matcher.batch_is_match(&["foo"]);
    });
    reject(&|| {
        matcher.batch_process(&["foo"]);
    });
    reject(&|| {
        matcher.batch_find_match(&["foo"]);
    });
    reject(&|| {
        matcher.batch_find_first_match(&["foo"]);
    });
    #[cfg(feature = "parallel")]
    {
        reject(&|| {
            matcher.par_batch_is_match(&["foo"]);
        });
        reject(&|| {
            matcher.par_batch_process(&["foo"]);
        });
        reject(&|| {
            matcher.par_batch_find_match(&["foo"]);
        });
        reject(&|| {
            matcher.par_batch_find_first_match(&["foo"]);
        });
    }
    matcher.for_each_match("foo bar", |_| {
        assert!(matcher.batch_is_match(&[]).is_empty());
        assert_eq!(matcher.batch_is_match(&[""]), [false]);
        assert!(matcher.batch_process(&[""])[0].is_empty());
        assert!(matcher.batch_find_match(&[""])[0].is_none());
        assert!(matcher.batch_find_first_match(&[""])[0].is_none());
        #[cfg(feature = "parallel")]
        {
            assert_eq!(matcher.par_batch_is_match(&[""]), [false]);
            assert!(matcher.par_batch_process(&[""])[0].is_empty());
            assert!(matcher.par_batch_find_match(&[""])[0].is_none());
            assert!(matcher.par_batch_find_first_match(&[""])[0].is_none());
        }
        true
    });
}
