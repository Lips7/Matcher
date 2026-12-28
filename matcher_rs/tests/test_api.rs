use matcher_rs::{Matcher, MatcherBuilder, RuleId, Transform};

#[test]
fn builder_preserves_result_shape() {
    let matcher = MatcherBuilder::new()
        .add_expression(7, Transform::NONE, "hello")
        .add_expression(8, Transform::NONE, String::from("world"))
        .build()
        .unwrap();
    let mut output: Vec<RuleId> = Vec::new();
    matcher.match_ids_into("hello world", &mut output);
    assert_eq!(output.len(), 2);
    assert!(output.contains(&7));
    assert_eq!(matcher.rule(7).unwrap().text, "hello");
    assert_eq!(matcher.rule(8).unwrap().text, "world");
    assert_eq!(matcher.rule(9), None);
}

#[test]
fn first_valid_id_wins_across_transforms() {
    for t in [Transform::NONE, Transform::DELETE, Transform::NORMALIZE] {
        let matcher = Matcher::builder()
            .add_expression(0, t, "a||b")
            .add_expression(0, Transform::NONE, "a")
            .add_expression(0, t, "b")
            .build()
            .unwrap();
        assert!(matcher.is_match("a"));
        assert!(!matcher.is_match("b"));
    }
}

#[test]
fn batch_methods_preserve_input_order() {
    let matcher = MatcherBuilder::new()
        .add_expression(1, Transform::NONE, "yes")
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
        .add_expression(1, Transform::NONE, "apple&pie~spoiled")
        .add_expression(2, Transform::NONE, "a{2,}")
        .add_expression(4, Transform::DELETE, "ab&a-b")
        .add_expression(3, Transform::VARIANT | Transform::ROMANIZE, "国&中")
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

#[test]
fn single_into_replaces_existing_results_even_for_empty_input() {
    let matcher = matcher_rs::Matcher::builder()
        .add_expression(1, matcher_rs::Transform::NONE, "cat")
        .add_expression(2, matcher_rs::Transform::NONE, "dog")
        .build()
        .unwrap();
    let mut ids = vec![99];
    let mut hits = matcher.find_all("dog");
    matcher.match_ids_into("cat", &mut ids);
    matcher.find_all_into("cat", &mut hits);
    assert_eq!(ids, [1]);
    assert_eq!(hits, matcher.find_all("cat"));
    matcher.match_ids_into("", &mut ids);
    matcher.find_all_into("", &mut hits);
    assert!(ids.is_empty());
    assert!(hits.is_empty());
}
