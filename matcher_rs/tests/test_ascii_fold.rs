use matcher_rs::{ProcessType as P, SimpleMatcher, text_process};

const RULES: [&str; 6] = [
    r"\balpha\b&beta~veto",
    "ffi&beta~veto",
    "gamma&gamma",
    "delta~veto",
    "epsilon|zeta",
    "eta&theta",
];

fn matcher(pipeline: P) -> SimpleMatcher {
    RULES
        .iter()
        .enumerate()
        .fold(SimpleMatcher::builder(), |builder, (id, rule)| {
            builder.add_word(pipeline, id as u32, *rule)
        })
        .build()
        .unwrap()
}

fn ids(matcher: &SimpleMatcher, text: &str) -> Vec<u32> {
    let mut ids = matcher
        .process(text)
        .iter()
        .map(|hit| hit.word_id)
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids
}

fn first(matcher: &SimpleMatcher, text: &str) -> Option<(u32, usize, usize)> {
    matcher
        .find_first_match(text)
        .map(|hit| (hit.result.word_id, hit.start, hit.end))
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
        let normalized = text_process(P::NORMALIZE, text);
        let expected = ids(&reference, &normalized);
        assert_eq!(ids(&folded, text), expected, "{text:?}");
        assert_eq!(folded.is_match(text), !expected.is_empty(), "{text:?}");
        assert_eq!(folded.find_match(text).is_some(), !expected.is_empty());
        let mut callbacks = Vec::new();
        folded.for_each_match(text, |hit| {
            callbacks.push(hit.word_id);
            false
        });
        callbacks.sort_unstable();
        assert_eq!(callbacks, expected);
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
    let other = SimpleMatcher::builder()
        .add_word(P::NORMALIZE | P::ROMANIZE_CHAR, 100, "omega")
        .build()
        .unwrap();
    let mixed = RULES
        .iter()
        .enumerate()
        .fold(SimpleMatcher::builder(), |builder, (id, rule)| {
            builder.add_word(P::NORMALIZE, id as u32, *rule)
        })
        .add_word(P::NORMALIZE | P::ROMANIZE_CHAR, 100, "omega")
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
