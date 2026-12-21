use std::collections::HashMap;

use matcher_rs::{Matcher, MatcherBuilder, RuleId, RuleTable, Transform};

#[test]
fn builder_and_table_preserve_result_shape() {
    let matcher = MatcherBuilder::new()
        .add_rule(7, Transform::NONE, "hello")
        .add_rule(8, Transform::NONE, String::from("world"))
        .build()
        .unwrap();
    let mut output: Vec<RuleId> = Vec::new();
    matcher.match_ids_into("hello world", &mut output);
    assert_eq!(output.len(), 2);
    assert!(output.contains(&7));
    assert_eq!(matcher.rule(7).unwrap().expression, "hello");
    assert_eq!(matcher.rule(8).unwrap().expression, "world");
    assert_eq!(matcher.rule(9), None);
    let mut table: RuleTable<'_> = HashMap::new();
    table.entry(Transform::NONE).or_default().insert(9, "table");
    assert!(Matcher::new(&table).unwrap().is_match("table text"));
}

#[test]
fn reject_duplicate_ids_in_any_transform() {
    for t in [Transform::NONE, Transform::DELETE, Transform::NORMALIZE] {
        assert!(matches!(
            Matcher::builder()
                .add_rule(0, Transform::NONE, "a")
                .add_rule(0, t, "b")
                .build(),
            Err(matcher_rs::MatcherError::DuplicateId { id: 0 })
        ));
    }
}

#[test]
fn batch_methods_preserve_input_order() {
    let matcher = MatcherBuilder::new()
        .add_rule(1, Transform::NONE, "yes")
        .build()
        .unwrap();
    assert_eq!(matcher.batch_is_match(&["yes", "no"]), [true, false]);
    let found = matcher.batch_find_any(&["no", "yes"]);
    assert!(found[0].is_none());
    assert_eq!(found[1].unwrap(), 1);
    assert_eq!(matcher.batch_match_ids(&["yes", "no"])[0][0], 1);
}

#[test]
fn positions_and_ids_agree_for_compound_and_transformed_rules() {
    let matcher = MatcherBuilder::new()
        .add_rule(1, Transform::NONE, "apple&pie~spoiled")
        .add_rule(2, Transform::NONE, "a&a")
        .add_rule(4, Transform::DELETE, "ab&a-b")
        .add_rule(3, Transform::VARIANT_NORM | Transform::ROMANIZE, "国&中")
        .build()
        .unwrap();
    for (text, ids) in [
        ("apple pie", vec![1]),
        ("apple pie spoiled", vec![]),
        ("aa", vec![2]),
        ("a-b", vec![4]),
        ("國中", vec![3]),
        ("old", vec![]),
        ("", vec![]),
    ] {
        let mut expected = matcher.match_ids(text);
        let mut actual: Vec<_> = matcher.find_all(text).iter().map(|h| h.id).collect();
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(expected, ids);
        assert_eq!(actual, expected);
    }
}
