use crate::{Matcher, Transform as P};

const RULES: [&str; 6] = [
    r"\balpha\b&beta~veto",
    "ffi&beta~veto",
    "gamma{2,}",
    "delta~veto",
    "epsilon|zeta",
    "eta&theta",
];

fn matcher(pipeline: P) -> Matcher {
    RULES
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (id, rule)| {
            builder.add_expression(id as u32, pipeline, *rule)
        })
        .build()
        .unwrap()
}

fn ids(matcher: &Matcher, text: &str) -> Vec<u32> {
    let mut ids = matcher.match_ids(text);
    ids.sort_unstable();
    ids
}

fn first(matcher: &Matcher, text: &str) -> Option<(u32, usize, usize)> {
    matcher.find(text).map(|hit| (hit.id, hit.start, hit.end))
}

#[test]
fn compound_guards_vetoes_and_thresholds_match_the_normalized_reference() {
    let folded = matcher(P::NORMALIZE);
    let reference = matcher(P::NONE);
    for text in [
        "",
        "ALPHA BETA",
        "XALPHA BETA",
        "ALPHA BETA VETO",
        "VETO beta alpha",
        "GAMMA",
        "GAMMA gamma",
        "DELTA",
        "DELTA veto",
        "EPSILON ZETA",
        "ETA THETA",
        "FFI BETA",
        "😀 ﬃ BETA",
        "ＡＬＰＨＡ beta",
        "😀 ﬃ BETA VETO",
    ] {
        let normalized = P::NORMALIZE.apply(text);
        let expected = ids(&reference, &normalized);
        assert_eq!(ids(&folded, text), expected, "{text:?}");
        assert_eq!(folded.is_match(text), !expected.is_empty(), "{text:?}");
        assert_eq!(folded.find_any(text).is_some(), !expected.is_empty());
        let mut positions: Vec<_> = folded.find_all(text).into_iter().map(|h| h.id).collect();
        positions.sort_unstable();
        assert_eq!(positions, expected);
        if text.is_ascii() {
            assert_eq!(
                first(&folded, text),
                first(&reference, &normalized),
                "{text:?}"
            );
        }
    }
    assert_eq!(first(&folded, "😀 ﬃ BETA"), Some((1, 5, 13)));
}

#[test]
fn shared_normalization_prefix_keeps_other_views_and_positions() {
    let normal = matcher(P::NORMALIZE);
    let other = Matcher::builder()
        .add_expression(100, P::NORMALIZE | P::ROMANIZE_COMPACT, "omega")
        .build()
        .unwrap();
    let mixed = RULES
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (id, rule)| {
            builder.add_expression(id as u32, P::NORMALIZE, *rule)
        })
        .add_expression(100, P::NORMALIZE | P::ROMANIZE_COMPACT, "omega")
        .build()
        .unwrap();
    for text in [
        "ALPHA BETA OMEGA",
        "😀 ﬃ BETA OMEGA",
        "OMEGA DELTA VETO",
        "nothing",
    ] {
        let mut expected = ids(&normal, text);
        expected.extend(ids(&other, text));
        expected.sort_unstable();
        assert_eq!(ids(&mixed, text), expected, "{text:?}");
        let earliest = [first(&normal, text), first(&other, text)]
            .into_iter()
            .flatten()
            .min_by_key(|&(id, start, end)| (start, end, id));
        assert_eq!(first(&mixed, text), earliest, "{text:?}");
    }
}
