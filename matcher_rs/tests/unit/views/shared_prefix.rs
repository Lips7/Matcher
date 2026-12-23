use crate::{Matcher, Transform as P};

fn assert_results(matcher: &Matcher, text: &str, ids: &[u32], first: Option<(u32, usize, usize)>) {
    let mut actual: Vec<_> = matcher.match_ids(text);
    actual.sort_unstable();
    assert_eq!(actual, ids, "{text:?}");
    assert_eq!(matcher.is_match(text), !ids.is_empty(), "{text:?}");
    assert_eq!(
        matcher.find_any(text).is_some(),
        !ids.is_empty(),
        "{text:?}"
    );
    assert_eq!(
        matcher.find(text).map(|hit| (hit.id, hit.start, hit.end)),
        first,
        "{text:?}"
    );
    let mut positions: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
    positions.sort_unstable();
    assert_eq!(positions, ids, "{text:?}");
}

#[test]
fn transformed_literals_at_source_chunk_boundaries() {
    let long_needle = "q".repeat(129);
    let roman_char = P::ROMANIZE_COMPACT.apply("中q").trim().to_owned();
    for (transform, needle, source, dense) in [
        (P::ROMANIZE, "zhong q", "中q", "界"),
        (P::ROMANIZE_COMPACT, roman_char.as_str(), "中q", "界"),
        (P::EMOJI, "fire q", "🔥q", "🔥"),
        (P::VARIANT, "国台", "國臺", "體"),
        (P::NORMALIZE, "ffiffi", "ﬃﬃ", "ﬀ"),
        (P::NORMALIZE, "a", "Ａ", "ﬀ"),
        (
            P::NORMALIZE,
            long_needle.as_str(),
            long_needle.as_str(),
            "ﬀ",
        ),
    ] {
        assert!(transform.apply(source).contains(needle));
        assert_eq!(transform.apply(needle), needle);
        let matcher = Matcher::builder()
            .add_expression(901, transform, needle)
            .build()
            .unwrap();

        for offset in [8192, 16384]
            .into_iter()
            .flat_map(|cut| (cut - 4)..=(cut + 2))
        {
            let dense_prefix = dense.repeat(24);
            let prefix = format!("{dense_prefix}{}", "x".repeat(offset - dense_prefix.len()));
            assert!(!transform.apply(&prefix).contains(needle));
            for present in [false, true] {
                let inserted = if present { source } else { "x" };
                let text = format!("{prefix}{inserted} {}", "x".repeat(20_480));
                let expected = transform.apply(&text).contains(needle);
                assert_eq!(expected, present, "{transform:?} at {offset}");
                assert_results(
                    &matcher,
                    &text,
                    if expected { &[901] } else { &[] },
                    expected.then_some((901, offset, offset + source.len())),
                );
            }
        }
    }
}

#[test]
fn transformed_literal_spans_empty_chunks() {
    let matcher = Matcher::builder()
        .add_expression(902, P::EMOJI, "ab")
        .build()
        .unwrap();
    let text = format!("{}xxxa{}b", "🔥".repeat(4095), "\u{fe0f}".repeat(12000));
    assert!(P::EMOJI.apply(&text).ends_with("ab"));
    assert_results(&matcher, &text, &[902], Some((902, 16383, text.len())));

    let matcher = Matcher::builder()
        .add_expression(903, P::EMOJI, "axb")
        .build()
        .unwrap();
    let text = format!(
        "{}xxxa{}x{}b",
        "🔥".repeat(4095),
        "\u{fe0f}".repeat(5461),
        "\u{fe0f}".repeat(6000)
    );
    assert!(P::EMOJI.apply(&text).ends_with("axb"));
    assert_results(&matcher, &text, &[903], Some((903, 16383, text.len())));
}
