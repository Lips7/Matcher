use std::borrow::Cow;

use crate::{
    Matcher, Transform,
    compiler::{Compiled, RuleSpec},
};

fn compile(words: &[String]) -> Compiled {
    Compiled::build(
        words
            .iter()
            .enumerate()
            .map(|(id, word)| RuleSpec {
                kind: crate::RuleKind::Expression,
                transform: Transform::NONE,
                id: id as u32,
                text: Cow::Owned(word.clone()),
            })
            .collect(),
    )
    .unwrap()
}

fn words(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("p{i:02}&q{i:02}~v{i:02}")).collect()
}

#[test]
fn masked_limits_and_priorities() {
    assert!(compile(&words(3)).rule_masks().is_none());
    assert!(compile(&words(4)).rule_masks().is_some());
    assert!(compile(&words(64)).rule_masks().is_some());
    assert!(compile(&words(65)).rule_masks().is_none());
    let direct = (0..4).map(|i| format!("p{i}&q{i}")).collect::<Vec<_>>();
    assert!(compile(&direct).direct_proofs());
    let anchored = (0..64)
        .map(|i| format!("common&tag{i:02}~blocked"))
        .collect::<Vec<_>>();
    assert!(compile(&anchored).anchor_plan().is_some());
    let mut invalid = words(4);
    for expr in ["a&b&c&d~x", "a{2,}~x", r"\ba\b&b~x"] {
        invalid[0] = expr.to_owned();
        assert!(compile(&invalid).rule_masks().is_none(), "{expr}");
    }
}

fn satisfied(expr: &str, text: &str) -> bool {
    let mut parts = expr.split('~');
    let positives = parts.next().unwrap();
    let hit = |segment: &str| segment.split('|').any(|word| text.contains(word));
    positives.split('&').all(hit) && !parts.any(hit)
}

#[test]
fn masked_matches_oracle() {
    let rules = [
        "a|ab&a|bc~bad",
        "ab&bc&c~stop~bad",
        "a&b~ab",
        "b|bc&c",
        "ab&c~stop",
        "abc&bc~bad",
    ];
    let compiled = compile(&rules.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert!(compiled.rule_masks().is_some());
    let matcher = rules
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, s)| {
            b.add_expression(i as u32, Transform::NONE, *s)
        })
        .build()
        .unwrap();
    for text in [
        "",
        "x",
        "a",
        "ab",
        "abc",
        "abc bad",
        "abc stop",
        "abc bad stop",
        "a b c",
        "bc",
        "ab ab ab",
        "zabcx",
        "bad abc",
    ] {
        let expected: Vec<_> = rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| satisfied(rule, text))
            .map(|(id, _)| id as u32)
            .collect();
        let all = matcher.match_ids(text);
        let mut actual: Vec<_> = all.to_vec();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{text}");
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(matcher.find_any(text).is_some(), !expected.is_empty());
        if let Some(first) = matcher.find(text) {
            assert!(all.contains(&first.id));
            assert!(text.get(first.start..first.end).is_some());
        } else {
            assert!(expected.is_empty());
        }
        let mut output = Vec::new();
        matcher.match_ids_into(text, &mut output);
        matcher.match_ids_into(text, &mut output);
        assert_eq!(output.len(), expected.len());
    }
}

#[test]
fn masked_high_bit_and_veto() {
    let rules = words(64);
    assert!(compile(&rules).rule_masks().is_some());
    let matcher = rules
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, s)| {
            b.add_expression(i as u32, Transform::NONE, s)
        })
        .build()
        .unwrap();
    let ids = |text| {
        let mut ids: Vec<_> = matcher.match_ids(text);
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids("p63 q63"), [63]);
    assert!(ids("p63 q63 v63").is_empty());
    assert_eq!(ids("p00 q00 p63 q63 v00"), [63]);
    let dense = "p63 q63 ".repeat(2048);
    assert_eq!(ids(&dense), [63]);
    let late = format!("{dense}v63");
    assert!(!matcher.is_match(&late));
    assert_eq!(matcher.find_any(&late), None);
    assert!(ids(&late).is_empty());
}
