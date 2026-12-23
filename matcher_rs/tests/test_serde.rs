#![cfg(feature = "serde")]

use matcher_rs::{Matcher, RuleKind, Transform};

#[test]
fn only_valid_rules_survive_a_round_trip() {
    let rows = r#"[
        {"id":9,"transform":0,"expression":"a~a"},
        {"id":9,"transform":0,"literal":"a~a"},
        {"id":9,"transform":4,"literal":"duplicate"},
        {"id":7,"transform":192,"literal":"bad flags"},
        {"id":8,"transform":512,"literal":"unknown flags"}
    ]"#;
    let m: Matcher = serde_json::from_str(rows).unwrap();
    assert_eq!(m.match_ids("a~a"), [9]);
    assert_eq!(
        serde_json::to_string(&m).unwrap(),
        r#"[{"id":9,"transform":0,"literal":"a~a"}]"#
    );
}

#[test]
fn rejects_ambiguous_or_invalid_rules() {
    for json in [
        r#"[[1,0,"foo"]]"#,
        r#"[{"id":7,"transform":0,"literal":"a","expression":"b"}]"#,
        r#"[{"id":7,"transform":0,"literal":"a","literal":"b"}]"#,
        r#"[{"id":7,"transform":0,"literal":"a","expression":null}]"#,
        r#"[{"id":7,"transform":0}]"#,
        r#"[{"id":7,"transform":0,"literal":"a","extra":true}]"#,
        r#"[{"id":7,"transform":192,"literal":"a"}]"#,
        r#"{"1":{"7":"a"}}"#,
    ] {
        assert!(serde_json::from_str::<Matcher>(json).is_err(), "{json}");
    }
}

#[test]
fn flat_rules_round_trip_in_id_order() {
    for transform in [0, 4] {
        let json = format!(
            r#"[{{"id":1,"transform":{transform},"literal":"a&b"}},{{"id":7,"transform":0,"expression":"c"}}]"#
        );
        let matcher: Matcher = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&matcher).unwrap(), json);
        assert_eq!(matcher.rule(1).unwrap().kind, RuleKind::Literal);
        assert_eq!(matcher.rule(7).unwrap().kind, RuleKind::Expression);
        assert!(!matcher.is_match("a b"));
    }
}

#[test]
fn transform_serde_uses_validated_bits() {
    for bits in 0..=512u16 {
        let decoded = serde_json::from_str::<Transform>(&bits.to_string());
        assert_eq!(decoded.ok(), Transform::checked(bits).ok());
    }
    assert!(serde_json::to_string(&(Transform::ROMANIZE | Transform::ROMANIZE_COMPACT)).is_err());
}

#[test]
fn decoded_builder_preserves_input_order_until_build() {
    use matcher_rs::MatcherBuilder;

    let invalid = r#"[{"id":7,"transform":0,"literal":"a","literal":"b"}]"#;
    assert!(serde_json::from_str::<MatcherBuilder<'static>>(invalid).is_err());

    let rows = String::from(
        r#"[
        {"id":7,"transform":65535,"literal":"invalid"},
        {"id":8,"transform":0,"literal":"first"}
    ]"#,
    );
    let builder: MatcherBuilder<'static> = serde_json::from_str(&rows).unwrap();
    drop(rows);
    let matcher = builder
        .add_raw(7, 0, RuleKind::Literal, "replacement")
        .add_expression(8, Transform::NONE, "duplicate")
        .build()
        .unwrap();
    assert_eq!(matcher.rule(7).unwrap().text, "replacement");
    assert_eq!(matcher.rule(8).unwrap().text, "first");
}
