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
