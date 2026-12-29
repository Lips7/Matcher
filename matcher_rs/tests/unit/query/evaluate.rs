use super::{Compiled, Scratch};
use crate::{RuleKind, Transform, compiler::RuleSpec};
use std::ops::ControlFlow;

fn rule(id: u32, transform: Transform, text: &str) -> RuleSpec<'_> {
    RuleSpec {
        id,
        transform,
        kind: RuleKind::Expression,
        text: text.into(),
    }
}

#[test]
fn completed_raw_group_can_settle_a_veto_before_normalization() {
    let c = Compiled::build(vec![
        rule(17, Transform::NONE, r"\bFoo\b~STOP"),
        rule(31, Transform::NORMALIZE, "foo&bar"),
    ])
    .unwrap();
    assert!(c.combined_index().is_some());
    let mut scratch = Scratch::new();
    let pad = ".".repeat(4096);
    // The raw rule can only settle after its entire view. A successful
    // search here avoids the final pending-nomination pass in any().
    assert_eq!(
        c.search(&format!("Foo{pad}stop"), &mut scratch, None),
        ControlFlow::Break(0)
    );
    for (head, tail, expected) in [
        ("Foo", "stop", &[17][..]),
        ("Foo", "STOP", &[]),
        ("foo", "BAR", &[31]),
        ("Foo", "STOP BAR", &[31]),
        ("Foo", "stop BAR", &[17, 31]),
        ("FooZ", "stop", &[]),
    ] {
        let text = format!("{head}{pad}{tail}");
        assert_eq!(c.is_match(&text), !expected.is_empty());
        let hit = c.find_any(&text);
        assert_eq!(hit.is_some(), !expected.is_empty());
        if let Some(id) = hit {
            assert!(expected.contains(&id));
        }
        let mut ids = Vec::new();
        c.append_match_ids(&text, &mut ids);
        ids.sort_unstable();
        assert_eq!(ids, expected);
    }
}

#[test]
fn companion_view_can_still_supply_the_veto() {
    let c = Compiled::build(vec![rule(17, Transform::DELETE, r"\bFoo\b~STOP")]).unwrap();
    assert!(c.combined_index().is_none());
    let pad = ".".repeat(4096);
    assert_eq!(c.find_any(&format!("Foo{pad}stop")), Some(17));
    assert_eq!(c.find_any(&format!("Foo{pad}S.T.O.P")), None);
}
