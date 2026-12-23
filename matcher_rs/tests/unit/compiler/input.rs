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
    assert!(matcher.compiled.input_groups("xyz", None).is_empty());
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
