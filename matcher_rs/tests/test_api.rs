use std::{borrow::Cow, collections::HashMap};

use matcher_rs::{ProcessType, SimpleMatcher, SimpleMatcherBuilder, SimpleResult, SimpleTable};

#[test]
fn builder_and_table_preserve_result_shape() {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::NONE, 7, "hello")
        .add_word(ProcessType::NONE, 8, String::from("world"))
        .build()
        .unwrap();
    let mut output: Vec<SimpleResult<'_>> = Vec::new();
    matcher.process_into("hello world", &mut output);
    assert_eq!(output.len(), 2);
    assert!(
        output
            .iter()
            .any(|result| result.word_id == 7 && result.word == "hello")
    );
    assert!(
        output
            .iter()
            .all(|result| matches!(result.word, Cow::Borrowed(_)))
    );

    let mut table: SimpleTable<'_> = HashMap::new();
    table
        .entry(ProcessType::NONE)
        .or_default()
        .insert(9, "table");
    assert!(SimpleMatcher::new(&table).unwrap().is_match("table text"));
}

#[test]
fn callback_rejects_reentry_and_true_stops() {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::NONE, 1, "outer")
        .add_word(ProcessType::NONE, 2, "inner")
        .build()
        .unwrap();
    let nested = std::panic::catch_unwind(|| {
        matcher.for_each_match("outer inner", |_| matcher.is_match("inner"));
    });
    assert!(nested.is_err());
    assert!(matcher.is_match("inner"));
    let mut calls = 0;
    let stopped = matcher.for_each_match("outer inner", |_| {
        calls += 1;
        true
    });
    assert!(stopped);
    assert_eq!(calls, 1);
}

#[test]
fn transformed_callback_unwind_releases_cached_views() {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::DELETE, 1, "hello")
        .add_word(ProcessType::DELETE, 2, "world")
        .build()
        .unwrap();
    let interrupted = std::panic::catch_unwind(|| {
        matcher.for_each_match("he-llo", |_| panic!("stop"));
    });
    assert!(interrupted.is_err());
    assert!(!matcher.is_match("he"));
    assert_eq!(matcher.process("wo-rld")[0].word_id, 2);
    let hit = matcher.find_first_match("he-llo").unwrap();
    assert_eq!((hit.start, hit.end), (0, 6));
}

#[test]
fn batch_methods_preserve_input_order() {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::NONE, 1, "yes")
        .build()
        .unwrap();
    assert_eq!(matcher.batch_is_match(&["yes", "no"]), [true, false]);
    let found = matcher.batch_find_match(&["no", "yes"]);
    assert!(found[0].is_none());
    assert_eq!(found[1].as_ref().unwrap().word_id, 1);
    assert_eq!(matcher.batch_process(&["yes", "no"])[0][0].word, "yes");
}

#[test]
fn callback_and_process_agree_for_compound_and_transformed_rules() {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::NONE, 1, "old")
        .add_word(ProcessType::NONE, 1, "apple&pie~spoiled")
        .add_word(ProcessType::NONE, 2, "a&a")
        .add_word(ProcessType::DELETE, 1, "ab&a-b")
        .add_word(
            ProcessType::VARIANT_NORM | ProcessType::ROMANIZE,
            3,
            "国&中",
        )
        .build()
        .unwrap();
    for (text, ids) in [
        ("apple pie", vec![1]),
        ("apple pie spoiled", vec![]),
        ("aa", vec![2]),
        ("a-b", vec![1]),
        ("國中", vec![3]),
        ("old", vec![]),
        ("", vec![]),
    ] {
        let mut expected: Vec<_> = matcher
            .process(text)
            .into_iter()
            .map(|r| (r.word_id, r.word.into_owned()))
            .collect();
        let mut actual = Vec::new();
        assert!(!matcher.for_each_match(text, |r| {
            actual.push((r.word_id, r.word.into_owned()));
            false
        }));
        expected.sort();
        actual.sort();
        assert_eq!(
            expected.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            ids,
            "{text:?}"
        );
        assert_eq!(actual, expected, "{text:?}");
    }
}
