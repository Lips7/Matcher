// Small independent model: four symbols form a 2x2 table with row and
// column caps. Each occurrence uses one row and one column. With all four
// cells available, any total up to both sums can be distributed.
use matcher_rs::{Match, Matcher, Transform};

pub fn check(need: usize, caps: [usize; 4], text: &str) {
    let [ab, cd, ac, bd] = caps;
    let expression =
        format!("a|b|c|d{{{need}}}&a|b{{0,{ab}}}&c|d{{0,{cd}}}&a|c{{0,{ac}}}&b|d{{0,{bd}}}");
    let possible = need <= (ab + cd).min(ac + bd);
    let Ok(matcher) = Matcher::builder()
        .add_expression(1, Transform::NONE, &expression)
        .build()
    else {
        assert!(!possible, "rejected {expression}");
        return;
    };
    assert!(possible, "accepted {expression}");

    let mut counts = [0; 4];
    let mut offsets = Vec::new();
    for (i, ch) in text.bytes().enumerate() {
        if (b'a'..=b'd').contains(&ch) {
            counts[usize::from(ch - b'a')] += 1;
            offsets.push(i);
        }
    }
    let [a, b, c, d] = counts;
    let expected =
        (offsets.len() == need && a + b <= ab && c + d <= cd && a + c <= ac && b + d <= bd).then(
            || Match {
                id: 1,
                start: offsets[0],
                end: offsets[need - 1] + 1,
            },
        );
    assert_eq!(
        matcher.is_match(text),
        expected.is_some(),
        "{expression} on {text:?}"
    );
    assert_eq!(matcher.find(text), expected, "{expression} on {text:?}");
    assert_eq!(matcher.find_all(text), expected.as_slice());
    assert_eq!(
        matcher.match_ids(text),
        expected.map(|hit| hit.id).as_slice()
    );
}
