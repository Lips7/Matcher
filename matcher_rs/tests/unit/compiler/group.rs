use super::*;
use crate::query::Goal;
use crate::{
    Matcher,
    compiler::{Compiled, RuleSpec},
};

const WORDS: [&str; 18] = [
    "alpha", "beta", "cat", "delta", "ffi", "gamma", "hotel", "india", "juliet", "kilo", "lima",
    "mango", "november", "omega", "papa", "quebec", "ae", "ss",
];

#[test]
fn folded_plan_is_narrow_and_preserves_pipeline_identity() {
    let build = |pipeline, words: &[&str]| {
        Compiled::build(
            words
                .iter()
                .enumerate()
                .map(|(id, word)| RuleSpec {
                    kind: crate::RuleKind::Expression,
                    transform: pipeline,
                    id: id as u32,
                    text: (*word).into(),
                })
                .collect(),
        )
        .unwrap()
    };
    let compile = |pipeline, words: &[&str]| {
        let Compiled::General(g) = build(pipeline, words) else {
            panic!("expected general dictionary")
        };
        g
    };
    let compiled = compile(Transform::NORMALIZE, &WORDS);
    let group = &compiled.groups[0];
    assert!(group.ascii_folded);
    assert_eq!(group.pipeline, Transform::NORMALIZE);
    assert_eq!(group.search_pipeline("ALPHA"), Transform::NONE);
    assert_eq!(group.search_pipeline("ﬃ"), Transform::NORMALIZE);
    let ascii = "x".repeat(crate::search::MIN_BLOCK_BYTES);
    let late = format!("{ascii}ﬃ");
    assert!(group.stream_dfa(&late, Goal::First).is_some());
    assert!(group.stream_dfa(&late, Goal::Positions).is_none());
    assert!(group.stream_dfa(&ascii, Goal::Ids).is_none());
    assert!(group.stream_dfa(&late, Goal::Ids).is_none());
    assert!(group.stream_dfa("ﬃ", Goal::Ids).is_none());
    let middle = format!("{ascii}ﬃ{ascii}");
    assert!(group.stream_dfa(&middle, Goal::Ids).is_some());
    // The midpoint falls inside the two-byte UTF-8 scalar.
    let half = crate::search::MIN_BLOCK_BYTES - 1;
    let split = format!("{}é{}", "x".repeat(half), "x".repeat(half));
    assert!(!split.is_char_boundary(split.len() / 2));
    assert!(group.stream_dfa(&split, Goal::Ids).is_some());
    let delete = compile(Transform::DELETE, &WORDS);
    let group = &delete.groups[0];
    assert!(group.stream_dfa(&ascii, Goal::Ids).is_none());
    assert!(group.stream_dfa(&middle, Goal::Ids).is_none());
    assert!(group.stream_dfa("a-lpha", Goal::Ids).is_none());
    assert!(group.stream_dfa(&ascii, Goal::Positions).is_none());
    assert!(
        group
            .stream_dfa(&"a-".repeat(ascii.len()), Goal::Positions)
            .is_some()
    );
    assert!(!compile(Transform::NORMALIZE, &WORDS[..2]).groups[0].ascii_folded);
    assert!(!compile(Transform::NORMALIZE, &WORDS[..3]).groups[0].ascii_folded);
    assert!(compile(Transform::NORMALIZE, &WORDS[..4]).groups[0].ascii_folded);
    assert!(!compile(Transform::NORMALIZE, &WORDS[..1]).groups[0].ascii_folded);
    assert!(build(Transform::NONE, &WORDS).plain_rules().is_some());
    assert!(
        compile(Transform::NORMALIZE | Transform::DELETE, &WORDS)
            .groups
            .iter()
            .all(|group| !group.ascii_folded)
    );
    let shared = (0..16).map(|i| format!("service-{i}")).collect::<Vec<_>>();
    let shared = shared.iter().map(String::as_str).collect::<Vec<_>>();
    assert!(!compile(Transform::NORMALIZE, &shared).groups[0].ascii_folded);
    let mut compound = WORDS.to_vec();
    compound[0] = "alpha&beta";
    assert!(compile(Transform::NORMALIZE, &compound).groups[0].ascii_folded);
    compound[0] = r"\balpha\b~beta";
    assert!(compile(Transform::NORMALIZE, &compound).groups[0].ascii_folded);
}

#[test]
fn folded_ids_cover_ascii_and_unicode_at_different_offsets() {
    let padding = "x".repeat(crate::search::MIN_BLOCK_BYTES);
    for transform in [Transform::NORMALIZE, Transform::DELETE] {
        let matcher = WORDS
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |builder, (id, word)| {
                builder.add_expression(id as u32, transform, *word)
            })
            .build()
            .unwrap();
        for (text, expected) in [
            ("alpha beta".to_owned(), vec![0, 1]),
            (format!("{padding} alpha beta"), vec![0, 1]),
            (
                format!("{padding} ﬃ {padding} alpha"),
                if transform == Transform::NORMALIZE {
                    vec![0, 4]
                } else {
                    vec![0]
                },
            ),
            (
                format!("{padding} alpha ﬃ"),
                if transform == Transform::NORMALIZE {
                    vec![0, 4]
                } else {
                    vec![0]
                },
            ),
            (
                format!(
                    "{}é{} alpha",
                    "x".repeat(crate::search::MIN_BLOCK_BYTES - 1),
                    "x".repeat(crate::search::MIN_BLOCK_BYTES - 1)
                ),
                vec![0],
            ),
        ] {
            let mut ids = matcher.match_ids(&text);
            ids.sort_unstable();
            assert_eq!(ids, expected);
        }
        if transform == Transform::DELETE {
            assert_eq!(matcher.match_ids("al-pha"), [0]);
        }
    }
}

#[test]
fn folded_ascii_and_unicode_projection_agree_with_literals() {
    let matcher = WORDS
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (id, word)| {
            builder.add_expression(id as u32, Transform::NORMALIZE, *word)
        })
        .build()
        .unwrap();
    for (text, expected, first) in [
        ("XX ALPHA beta", vec![0, 1], Some((0, 3..8))),
        ("😀 ﬃ BETA", vec![1, 4], Some((4, 5..8))),
        ("😀 Æ ALPHA", vec![0], Some((0, 8..13))),
        ("KILO ẞ", vec![9, 17], Some((9, 0..6))),
        ("nothing here", vec![], None),
    ] {
        let mut ids = matcher.match_ids(text);
        ids.sort_unstable();
        assert_eq!(ids, expected, "{text}");
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(
            matcher.find(text).map(|hit| (hit.id, hit.start..hit.end)),
            first
        );
        assert_eq!(matcher.find_any(text).is_some(), !expected.is_empty());
        let mut positions: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
        positions.sort_unstable();
        assert_eq!(positions, expected);
    }
}

#[test]
fn folded_medium_dictionaries_keep_unicode_ranges_and_guards() {
    for count in [65, 101, 128] {
        let mut words = ["alpha", "beta", "ffi", "veto"].map(str::to_owned).to_vec();
        words.extend((4..count).map(|i| format!("{}word{i}", char::from(b'a' + (i % 26) as u8))));
        let mut builder = Matcher::builder();
        for (id, word) in words.iter().enumerate() {
            builder = builder.add_expression(id as u32, Transform::NORMALIZE, word.as_str());
        }
        let matcher = builder
            .add_expression(1000, Transform::NORMALIZE, r"\balpha\b~veto")
            .add_expression(1001, Transform::NORMALIZE, "alpha")
            .build()
            .unwrap();
        assert!(matcher.general().groups[0].ascii_folded);
        let text = "😀 ﬃ ALPHA";
        let first = matcher.find(text).unwrap();
        assert_eq!((first.id, first.start, first.end), (2, 5, 8));
        let ids = |text| {
            let mut ids: Vec<_> = matcher.match_ids(text);
            ids.sort_unstable();
            ids
        };
        assert_eq!(ids(text), [0, 2, 1000, 1001]);
        assert_eq!(ids("ALPHA veto"), [0, 3, 1001]);
        assert!(matcher.is_match("ＢＥＴＡ"));
        assert!(!matcher.is_match("unrelated"));
    }
}

#[test]
fn folded_index_handles_mixed_words_and_unicode_edits() {
    let words = ["a猫", "b猫", "café", "dass", "e尾", "南a", "zoo", "f猫t"];
    let make = |selected: &[&str]| {
        selected
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (id, word)| {
                b.add_literal(id as u32, Transform::NORMALIZE, *word)
            })
            .build()
            .unwrap()
    };
    let both = make(&words);
    let group = &both.general().groups[0];
    assert!(group.ascii_folded);
    assert_eq!(group.search_pipeline("DASS 💡"), Transform::NONE);
    assert_eq!(group.search_pipeline("daß"), Transform::NORMALIZE);
    let single: Vec<_> = words.iter().map(|w| make(&[*w])).collect();
    for pad in [0, 61, 126, 4096] {
        for sample in [
            "A猫",
            "daß",
            "café",
            "x F猫T 💡南A",
            "Ｂ猫",
            "ＤＡＳＳ",
            "cafe DASS A猫",
            "南x",
        ] {
            let text = format!("{}{sample}", "x".repeat(pad));
            let mut expected = single
                .iter()
                .enumerate()
                .filter_map(|(id, m)| m.find(&text).map(|h| (h.start, h.end, id as u32)))
                .collect::<Vec<_>>();
            expected.sort_unstable();
            let key = |m: crate::Match| (m.start, m.end, m.id);
            assert_eq!(
                both.find(&text).map(key),
                expected.first().copied(),
                "{sample}"
            );
            let mut got = both
                .find_all(&text)
                .into_iter()
                .map(key)
                .collect::<Vec<_>>();
            got.sort_unstable();
            assert_eq!(got, expected, "{sample}");
            assert_eq!(both.is_match(&text), !expected.is_empty());
            let any = both.find_any(&text);
            assert_eq!(any.is_some(), !expected.is_empty());
            assert!(any.is_none_or(|id| expected.iter().any(|h| h.2 == id)));
            let mut ids = both.match_ids(&text);
            ids.sort_unstable();
            let mut expected_ids = expected.into_iter().map(|h| h.2).collect::<Vec<_>>();
            expected_ids.sort_unstable();
            assert_eq!(ids, expected_ids);
        }
    }
}

#[test]
fn later_start_can_shorten_the_completion_of_a_direct_proof() {
    let long = format!("abcd{}", "e".repeat(60));
    let tail = "e".repeat(64);
    let mut rule = format!("abcd&{long}|{tail}|eeee");
    for id in 0..12 {
        rule.push_str(&format!("|zz{id:02}"));
    }
    let matcher = Matcher::builder()
        .add_expression(7, Transform::NONE, rule.as_str())
        .build()
        .unwrap();
    // At start zero the long alternative completes at byte 64. At
    // start four, the 64-byte alternative reaches byte 68 before the
    // short alternative can improve the completion to byte eight.
    let text = format!("abcd{tail}");
    let hit = matcher.find(&text).unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (7, 0, 8));
    assert_eq!(matcher.find_all(&text), [hit]);

    // Also exercise all-proofs collection without the single-rule shortcut.
    let matcher = Matcher::builder()
        .add_expression(7, Transform::NONE, rule.as_str())
        .add_expression(8, Transform::NONE, "nope")
        .build()
        .unwrap();
    assert_eq!(matcher.find(&text), Some(hit));
    assert_eq!(matcher.find_all(&text), [hit]);
    // Keep the same start-order proof across full blocks and dense
    // fallback, including a batch where another row is empty.
    let full = format!("{text}{}", "e".repeat(8192));
    assert_eq!(matcher.find(&full), Some(hit));
    assert_eq!(matcher.find_all(&full), [hit]);
    assert_eq!(matcher.batch_find(&["", &full]), [None, Some(hit)]);
}

#[test]
fn dense_prefix_fallback_preserves_exact_counts_across_a_full_block() {
    let mut builder = Matcher::builder().add_expression(7, Transform::NONE, "aaaa{4100}");
    let fillers: Vec<_> = (0..15).map(|i| format!("zz{i:02}")).collect();
    for (i, filler) in fillers.iter().enumerate() {
        builder = builder.add_expression(10 + i as u32, Transform::NONE, filler.as_str());
    }
    let matcher = builder.build().unwrap();
    // The first seven overlapping starts are probed individually.
    // The eighth starts a complete block on the dense fallback.
    let text = "a".repeat(4103);
    let hit = matcher.find(&text).unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (7, 0, 4103));
    assert_eq!(matcher.find_all(&text), [hit]);
    assert_eq!(matcher.match_ids(&text), [7]);
    assert!(!matcher.is_match(&text[1..]));
    assert!(!matcher.is_match(&format!("{text}a")));
}
