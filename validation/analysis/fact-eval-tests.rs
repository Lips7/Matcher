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

#[test]
fn joined_fact_masks_preserve_counts_guards_and_shared_vetoes() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    for mut c in [
        Compiled::build(vec![
            rule(41, raw, r"\bcat\b&tail~stop"),
            rule(32, norm, r"\bcat\b&tail~stop"),
            rule(3, raw, "stop&tail~no"),
            rule(8, norm, "stop&tail~no"),
            rule(15, norm, "f{2,}&tail&cat~stop~no"),
            rule(77, raw, "aaa{2,}~tail"),
        ])
        .unwrap(),
        Compiled::build(vec![
            rule(8, raw, "Cat&tail~STOP"),
            rule(17, norm, r"\bcat\b&tail~stop"),
            rule(3, norm, "f{2,}&tail&cat"),
            rule(77, raw, "aaa{2,}"),
        ])
        .unwrap(),
    ] {
        for len in [0, 512, 4096] {
            let gap = ".".repeat(len);
            for (head, tail) in [
                ("cat", "tail"),
                ("Cat ", " TAIL"),
                ("bobcat ", "tail"),
                ("aaaa ", ""),
                ("cat ﬃ ", " tail"),
                ("cat ff tail ", "stop"),
                ("cat ff tail ", "STOP no"),
                ("", "miss"),
            ] {
                let text = format!("{head}{gap}{tail}");
                let mut ids = vec![];
                c.append_match_ids(&text, &mut ids);
                ids.sort_unstable();
                let masks = c.facts.masks.take().unwrap();
                let mut expected = vec![];
                c.append_match_ids(&text, &mut expected);
                expected.sort_unstable();
                assert_eq!(ids, expected, "{head} {len} {tail}");
                c.facts.masks = Some(masks);
                assert_eq!(c.is_match(&text), !ids.is_empty());
            }
        }
    }
}

#[test]
fn joined_fact_masks_include_rule_64_and_fall_back_at_capacity() {
    let words: Vec<_> = (0..65).map(|i| format!("a{i}z&b{i}z")).collect();
    for n in [64, 65] {
        let c = Compiled::build(
            words[..n]
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    rule(
                        10 + i as u32,
                        if i % 2 == 0 {
                            Transform::NONE
                        } else {
                            Transform::NORMALIZE
                        },
                        w,
                    )
                })
                .collect(),
        )
        .unwrap();
        assert!(c.combined_index().is_some());
        assert_eq!(c.facts.masks.is_some(), n == 64);
        let mut ids = vec![];
        c.append_match_ids("A63Z B63Z", &mut ids);
        assert_eq!(ids, [73]);
    }
    let c = Compiled::build(vec![
        rule(8, Transform::NONE, "one&two&three&four"),
        rule(17, Transform::NORMALIZE, "cat&tail"),
    ])
    .unwrap();
    assert!(c.combined_index().is_some());
    assert!(c.facts.masks.is_none());
}
