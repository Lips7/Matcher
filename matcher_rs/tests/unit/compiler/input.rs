use std::sync::Arc;

use super::{InputPlan, Transform as P};
use crate::Matcher;

#[test]
fn filter_requires_a_witness_in_any_eligible_view() {
    let mut matcher = Matcher::builder()
        .add_expression(1, P::ROMANIZE_COMPACT, "天气|日历")
        .add_expression(2, P::DELETE, "a-b&ab~cancel")
        .add_expression(3, P::NORMALIZE, "ffi{2,}~bad")
        .add_expression(4, P::VARIANT | P::DELETE | P::NORMALIZE, "臺灣&中國")
        .build()
        .unwrap();
    assert!(matches!(matcher.compiled.input, InputPlan::Filter(_)));
    assert!(matcher.compiled.input_groups("xyz", None, false).is_empty());
    let texts = [
        "xyz",
        "天气",
        "tianqi",
        "a-b",
        "a-bcancel",
        "ﬃﬃ",
        "ﬃﬃbad",
        "臺-灣 中國",
        "🙂日历",
    ];
    let snapshot = |m: &Matcher, text: &str| {
        let mut words = m
            .match_ids(text)
            .into_iter()
            .map(|r| m.rule(r).unwrap().text.to_owned())
            .collect::<Vec<_>>();
        words.sort();
        let first = m
            .find(text)
            .map(|r| (r.start, r.end, m.rule(r.id).unwrap().text.to_owned()));
        (words, first, m.is_match(text))
    };
    let actual = texts.map(|s| snapshot(&matcher, s));
    Arc::get_mut(&mut matcher.compiled).unwrap().input = InputPlan::Separate;
    assert_eq!(actual, texts.map(|s| snapshot(&matcher, s)));
}

#[test]
fn ascii_views_preserve_companions_alternatives_and_ties() {
    let mut matcher = Matcher::builder()
        .add_expression(20, P::NONE, "ab")
        .add_expression(4, P::VARIANT, "ab")
        .add_expression(5, P::VARIANT, "國&ab")
        .add_expression(6, P::NORMALIZE | P::DIACRITIC, "國|ab~bad")
        .add_expression(7, P::NORMALIZE | P::DELETE, "a-b&ab~stop")
        .add_expression(8, P::DELETE | P::VARIANT, r"\bab\b{2,}")
        .add_expression(9, P::DIGIT, "壹")
        .add_expression(10, P::NORMALIZE | P::EMOJI, "ABC")
        .build()
        .unwrap();
    let ascii = matcher.compiled.input_groups("a-b AB", None, false);
    assert!(ascii.len() < matcher.compiled.groups.len());
    assert!(
        ascii
            .iter()
            .all(|g| g.pipeline.without(crate::views::ASCII_STAGES).is_empty())
    );
    assert_eq!(matcher.find("ab!").unwrap().id, 4);
    let snapshot = |m: &Matcher, s: &str| {
        let mut hits = m.find_all(s);
        hits.sort_by_key(|h| h.id);
        let mut ids = m.match_ids(s);
        ids.sort_unstable();
        assert!(ids.iter().copied().eq(hits.iter().map(|h| h.id)));
        assert_eq!(m.is_match(s), !ids.is_empty());
        assert_eq!(
            m.find(s),
            hits.iter().min_by_key(|h| (h.start, h.end, h.id)).copied()
        );
        match m.find_any(s) {
            Some(id) => assert!(ids.contains(&id)),
            None => assert!(ids.is_empty()),
        }
        hits
    };
    let inputs = [
        "ab!",
        "A-B ab",
        "a-b AB stop",
        "ab ab",
        "a-b",
        "ab BAD",
        "1 ABC",
        "國ab",
        "ＡＢ",
        "💡a-b",
        &"a-b AB ".repeat(600),
    ];
    let hits = inputs.map(|s| snapshot(&matcher, s));
    Arc::get_mut(&mut matcher.compiled).unwrap().input = InputPlan::Separate;
    assert_eq!(hits, inputs.map(|s| snapshot(&matcher, s)));
}

#[test]
fn ascii_can_rule_out_every_group() {
    let m = Matcher::builder()
        .add_literal(1, P::NORMALIZE, "猫")
        .add_literal(2, P::VARIANT, "國")
        .build()
        .unwrap();
    assert!(m.compiled.input_groups("ABC", None, false).is_empty());
    assert!(!m.is_match("ABC"));
    assert!(m.find("ABC").is_none());
    assert!(m.match_ids("ABC").is_empty());
    assert!(m.find_all("ABC").is_empty());
    assert_eq!(m.match_ids("ABC猫"), [1]);
}

#[test]
fn unicode_views_keep_active_stages_and_fall_back_on_generated_changes() {
    let m = Matcher::builder()
        .add_literal(1, P::NONE, "中国")
        .add_literal(2, P::NORMALIZE, "a")
        .add_literal(3, P::VARIANT | P::NORMALIZE, "见")
        .add_literal(4, P::ROMANIZE_COMPACT, "zhongguo")
        .add_literal(5, P::DIGIT, "1")
        .build()
        .unwrap();
    let groups = |text| m.compiled.input_groups(text, None, false).len();
    let text = "中国A一";
    assert!(groups(text) < m.compiled.groups.len());
    let long = text.repeat(512);
    let original = m.compiled.groups.len();
    assert_eq!(m.compiled.input_groups(&long, None, true).len(), original);
    assert!(groups(&long) < original);
    assert_eq!(m.find(&long), m.find(text));
    let mut ids = m.match_ids(text);
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 4, 5]);
    // Fullwidth punctuation and letters fold entirely to ASCII.
    let folded = "中国，Ａ！";
    assert!(groups(folded) < original);
    assert_eq!(
        m.find_all(folded)
            .into_iter()
            .find(|h| h.id == 2)
            .map(|h| &folded[h.start..h.end]),
        Some("Ａ")
    );
    for text in ["見", "⾒"] {
        assert_eq!(groups(text), m.compiled.groups.len());
        assert_eq!(m.match_ids(text), [3]);
    }
}

fn checked_positions(m: &Matcher, s: &str) -> Vec<crate::Match> {
    let mut hits = m.find_all(s);
    hits.sort_by_key(|h| h.id);
    let mut ids = m.match_ids(s);
    ids.sort_unstable();
    assert!(ids.iter().copied().eq(hits.iter().map(|h| h.id)));
    assert_eq!(m.is_match(s), !ids.is_empty());
    assert_eq!(
        m.find(s),
        hits.iter().min_by_key(|h| (h.start, h.end, h.id)).copied()
    );
    match m.find_any(s) {
        Some(id) => assert!(ids.contains(&id)),
        None => assert!(ids.is_empty()),
    }
    hits
}

#[test]
fn stable_raw_terms_only_prove_positive_witnesses() {
    let p = P::NORMALIZE | P::VARIANT;
    let m = Matcher::builder()
        .add_expression(1, p, "见")
        .add_expression(2, p, "速度")
        .add_expression(3, p, "服务~慢")
        .build()
        .unwrap();
    assert!(m.compiled.direct_majority().unwrap().stable_terms);
    for (doc, ids) in [
        ("服务慢".to_owned(), vec![]),
        ("服务慢⾒".to_owned(), vec![1]),
        ("速度⾒".to_owned(), vec![1, 2]),
        ("⾒速度".to_owned(), vec![1, 2]),
        (format!("{}速度", "ξ".repeat(63)), vec![2]),
        (format!("{}⾒", "ξ".repeat(80)), vec![1]),
    ] {
        let hits = checked_positions(&m, &doc);
        assert_eq!(hits.iter().map(|h| h.id).collect::<Vec<_>>(), ids);
    }
}

#[test]
fn raw_mask_proves_conjunctions_but_waits_for_generated_vetoes() {
    let p = P::NORMALIZE | P::VARIANT;
    let m = Matcher::builder()
        .add_expression(1, p, "甲&乙")
        .add_expression(2, p, "丙~见")
        .add_expression(3, p, "甲甲")
        .add_expression(4, p, "丁")
        .add_expression(5, p, "戊")
        .build()
        .unwrap();
    let g = m.compiled.direct_majority().unwrap();
    assert!(g.stable_terms && g.local_masks().is_some());
    for (s, ids) in [
        ("甲ß乙", vec![1]),
        ("丙", vec![2]),
        ("丙⾒", vec![]),
        ("丙甲⾒乙", vec![1]),
        ("⾒", vec![]),
        ("丙甲乙", vec![1, 2]),
    ] {
        let hits = checked_positions(&m, s);
        assert_eq!(hits.iter().map(|h| h.id).collect::<Vec<_>>(), ids);
    }
    let crossing = format!("丙{}⾒", "ξ".repeat(64));
    assert!(checked_positions(&m, &crossing).is_empty());
}
