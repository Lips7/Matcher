#[path = "literal_views/first.rs"]
mod first;
#[path = "literal_views/shared_prefix.rs"]
mod shared_prefix;

#[test]
fn long_normalized_ids_preserve_shared_subscribers() {
    use matcher_rs::{Matcher, Transform as P};

    let rules = [
        (9001, "alphaquartz|sharedmarker"),
        (7, "bravomarble|sharedmarker"),
        (u32::MAX, "ffi"),
        (0, "fi"),
        (42, "i"),
        (300, "deltaforest"),
        (81, "echogarden"),
        (501, "foxtrotriver"),
        (22, "golfmeadow"),
        (19, "alphaquartz"),
    ];
    let matcher = rules
        .iter()
        .fold(Matcher::builder(), |b, &(id, rule)| {
            b.add_expression(id, P::NORMALIZE, rule)
        })
        .build()
        .unwrap();

    for (input, expected) in [
        ("ﬃ ﬃ", &[0, 42, u32::MAX][..]),
        ("fＦＩ", &[0, 42, u32::MAX][..]),
        ("f𐀀f𐀀i", &[42][..]),
        (
            "aＬＰＨＡＱＵＡＲＴz sharedmarker alphaquartz",
            &[7, 19, 9001][..],
        ),
        ("𐀀", &[][..]),
    ] {
        // Non-ASCII padding keeps the long-input streaming path eligible.
        let text = format!("界 {input} {}", "界".repeat(1600));
        let mut ids = matcher.match_ids(&text);
        ids.sort_unstable();
        assert_eq!(ids, expected, "{input}");
        // Even when both alternatives match, return one proof for their rule.
        let mut proofs = matcher.find_all(&text);
        proofs.sort_unstable_by_key(|hit| hit.id);
        assert!(proofs.iter().map(|hit| hit.id).eq(expected.iter().copied()));
        assert_eq!(matcher.is_match(&text), !expected.is_empty(), "{input}");
        match matcher.find_any(&text) {
            Some(id) => assert!(expected.contains(&id), "{input} returned {id}"),
            None => assert!(expected.is_empty(), "{input}"),
        }
    }
    // An isolated expansion in an ASCII document must still deliver
    // every subscriber, including overlapping literals.
    let padding = "x".repeat(4096);
    let mut ids = matcher.match_ids(&format!("{padding}ﬃ{padding}"));
    ids.sort_unstable();
    assert_eq!(ids, [0, 42, u32::MAX]);
}

#[test]
fn long_ascii_views_match_independent_literal_proofs() {
    use matcher_rs::{Matcher, Transform as P};

    let mut rules = Vec::new();
    for pipeline in [P::DELETE, P::NORMALIZE] {
        for word in [
            "alphabet",
            "pha",
            "ffi",
            "fi",
            "f",
            "i",
            "omega",
            // Push each group past the 63-byte Shift-And budget.
            "distantmarker",
            "unrelatedmarker",
            "anothermarker",
        ]
        .into_iter()
        // Both groups assign their first shared fact to the same local slot.
        .chain(std::iter::repeat_n("alpha", 8))
        {
            rules.push((rules.len() as u32 + 1, pipeline, word));
        }
    }
    let mut builder = Matcher::builder();
    let mut singles = Vec::new();
    for &(id, pipeline, word) in &rules {
        builder = builder.add_literal(id, pipeline, word);
        singles.push(
            Matcher::builder()
                .add_literal(id, pipeline, word)
                .build()
                .unwrap(),
        );
    }
    let combined = builder.build().unwrap();
    let texts = [
        "🙂al-pha".to_owned(),
        "🙂ＡＬＰＨＡ".to_owned(),
        "🙂alpha alphabet pha omega ffi fi".to_owned(),
        "🙂nothing".to_owned(),
        format!("{}al{}phabet omega", "-".repeat(80), "-".repeat(96)),
        format!("{}ﬃ ALPHABET alpha OMEGA", "x".repeat(80)),
        "alphabet alpha ﬃ omega ".repeat(80),
        format!("{}omega ALPHA", "x".repeat(128)),
        // A clean middle sample must not hide edits near the end.
        format!("{}al-phabet ﬃ", "x".repeat(8192)),
        format!("Title\n{}al-pha", "界".repeat(1500)),
        format!("  ＡＬＰＨＡ{}ﬃ", "界".repeat(1500)),
        format!("alpha{}ＯＭＥＧＡ", "界".repeat(1500)),
        format!("{}{}", "al-pha ＡＬＰＨＡ ".repeat(32), "界".repeat(1800)),
        format!("ＡＬＰＨＡ{}", "x".repeat(8192)),
        // Cross the ASCII probe at 64 bytes on both sides of the stream cutoff.
        format!("{}al-pha{}", "x".repeat(61), "x".repeat(4095 - 67)),
        format!("{}al-pha{}", "x".repeat(61), "x".repeat(4096 - 67)),
        format!("{}al-pha{}", "x".repeat(61), "x".repeat(8192)),
        format!("{}ﬃ{}", "x".repeat(63), "x".repeat(8192)),
        format!("{}ALPHA{}", "x".repeat(2046), "x".repeat(6144)),
        format!("{}al-pha{}", "x".repeat(4094), "x".repeat(4096)),
        format!("{}ＯＭＥＧＡ", "x".repeat(8192)),
        "界".repeat(1500),
        "x".repeat(128),
    ];
    for text in texts {
        // Each single-rule matcher supplies its own original-byte projection.
        let mut expected: Vec<_> = singles
            .iter()
            .filter_map(|single| single.find(&text))
            .map(|hit| (hit.start, hit.end, hit.id))
            .collect();
        expected.sort_unstable();
        assert_eq!(
            combined.find(&text).map(|hit| (hit.start, hit.end, hit.id)),
            expected.first().copied(),
            "{text:?}"
        );
        let mut proofs = Vec::new();
        combined.find_all_into(&text, &mut proofs);
        let mut actual: Vec<_> = proofs
            .iter()
            .map(|hit| (hit.start, hit.end, hit.id))
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{text:?}");
        let mut ids = vec![u32::MAX];
        combined.match_ids_into(&text, &mut ids);
        ids.sort_unstable();
        let mut expected_ids: Vec<_> = expected.iter().map(|&(_, _, id)| id).collect();
        expected_ids.sort_unstable();
        assert_eq!(ids, expected_ids, "{text:?}");
        assert_eq!(combined.is_match(&text), !expected_ids.is_empty());
        match combined.find_any(&text) {
            Some(id) => assert!(expected_ids.contains(&id)),
            None => assert!(expected_ids.is_empty()),
        }
    }
}

#[test]
fn streaming_positions_emit_each_subscriber_once() {
    use matcher_rs::{Matcher, Transform as P};

    for (stage, first) in [(P::DELETE, "f-f-i"), (P::NORMALIZE, "ﬃ")] {
        let mut builder = Matcher::builder();
        for id in 0..8 {
            builder = builder.add_literal(id, stage, format!("distantmarker{id}"));
        }
        let matcher = builder
            .add_literal(81, stage, "ffi")
            .add_literal(42, stage, "ffi")
            .add_literal(93, stage, "fi")
            .build()
            .unwrap();
        let text = format!("界{first} ffi fi {}", "界".repeat(1500));
        let mut hits: Vec<_> = matcher
            .find_all(&text)
            .into_iter()
            .map(|m| (m.id, m.start, m.end))
            .collect();
        hits.sort_unstable();
        let end = "界".len() + first.len();
        let suffix = if stage == P::DELETE { 5 } else { 3 };
        assert_eq!(hits, [(42, 3, end), (81, 3, end), (93, suffix, end)]);

        // The last scalar can complete two patterns and three subscribers.
        // Repeated earlier hits must not count towards scan completion.
        let mut text = "distantmarker0 ".repeat(16);
        for i in 1..8 {
            text.push_str(&format!("distantmarker{i} "));
        }
        let start = text.len();
        text.push_str(first);
        text.push_str(&"界".repeat(1500));
        let mut hits = matcher.find_all(&text);
        hits.sort_unstable_by_key(|m| m.id);
        assert_eq!(hits.len(), 11);
        for (i, hit) in hits[..8].iter().enumerate() {
            assert_eq!(hit.id, i as u32);
            assert_eq!(hit.start, text.find(&format!("distantmarker{i}")).unwrap());
        }
        for (hit, id) in hits[8..].iter().zip([42, 81, 93]) {
            assert_eq!(hit.id, id);
            assert_eq!(hit.start, start + if id == 93 { suffix - 3 } else { 0 });
            assert_eq!(hit.end, start + first.len());
        }
    }
}

#[test]
fn emoji_ascii_views_preserve_source_ranges() {
    use matcher_rs::{Matcher, Transform as P};

    for flags in [P::EMOJI, P::VARIANT | P::EMOJI] {
        let matcher = Matcher::builder()
            .add_literal(1, flags, "fire")
            .add_literal(2, flags, "ire")
            .add_literal(3, flags, "firewoman")
            .add_literal(4, flags, "woman")
            .add_literal(5, flags, "thumbs_up")
            .add_literal(6, flags, "alpha")
            .add_literal(7, flags, "ALPHA")
            .add_literal(8, flags, "laptop")
            .add_expression(9, flags, "fire~veto")
            .add_expression(10, flags, "alpha&fire~veto")
            .build()
            .unwrap();
        let cases: &[(&str, &[(u32, &str)])] = &[
            ("猫🔥\u{fe0f}", &[(1, "🔥"), (2, "🔥"), (9, "🔥")]),
            ("👩\u{200d}💻", &[(4, "👩"), (8, "💻")]),
            ("👍🏽", &[(5, "👍")]),
            ("al\u{200d}🏽\u{fe0f}pha", &[(6, "al\u{200d}🏽\u{fe0f}pha")]),
            (
                "alpha🔥",
                &[
                    (1, "🔥"),
                    (2, "🔥"),
                    (6, "alpha"),
                    (9, "🔥"),
                    (10, "alpha🔥"),
                ],
            ),
            ("alpha🔥 veto", &[(1, "🔥"), (2, "🔥"), (6, "alpha")]),
            ("ALPHA", &[(7, "ALPHA")]),
            ("nothing", &[]),
        ];
        for &(doc, expected) in cases {
            let mut expected: Vec<_> = expected
                .iter()
                .map(|&(id, source)| {
                    let start = doc.find(source).unwrap();
                    (id, start, start + source.len())
                })
                .collect();
            expected.sort_unstable();
            let mut actual: Vec<_> = matcher
                .find_all(doc)
                .iter()
                .map(|hit| (hit.id, hit.start, hit.end))
                .collect();
            actual.sort_unstable();
            assert_eq!(actual, expected, "{flags:?} {doc:?}");
            assert_eq!(matcher.is_match(doc), !expected.is_empty());
        }
    }
}

#[test]
fn emoji_ascii_proofs_without_name_matches() {
    use matcher_rs::{Matcher, Transform as P};

    for flags in [P::EMOJI, P::VARIANT | P::EMOJI] {
        let matcher = Matcher::builder()
            .add_literal(1, flags, "qzxprobe")
            .add_literal(2, flags, "kzxgate")
            .add_expression(3, flags, "qzxprobe&kzxgate~kzxveto")
            .build()
            .unwrap();
        let cases: &[(&str, &[(u32, &str)])] = &[
            (
                "猫qzxprobe kzxgate",
                &[(1, "qzxprobe"), (2, "kzxgate"), (3, "qzxprobe kzxgate")],
            ),
            (
                "qzx\u{200d}🏽\u{fe0f}probe kzxgate",
                &[
                    (1, "qzx\u{200d}🏽\u{fe0f}probe"),
                    (2, "kzxgate"),
                    (3, "qzx\u{200d}🏽\u{fe0f}probe kzxgate"),
                ],
            ),
            (
                "qzxprobe kzxgate 🔥 kzxveto",
                &[(1, "qzxprobe"), (2, "kzxgate")],
            ),
            ("🔥 QZXPROBE", &[]),
        ];
        for &(doc, expected) in cases {
            let mut expected: Vec<_> = expected
                .iter()
                .map(|&(id, source)| {
                    let start = doc.find(source).unwrap();
                    (id, start, start + source.len())
                })
                .collect();
            expected.sort_unstable();
            let mut actual: Vec<_> = matcher
                .find_all(doc)
                .iter()
                .map(|hit| (hit.id, hit.start, hit.end))
                .collect();
            actual.sort_unstable();
            assert_eq!(actual, expected, "{flags:?} {doc:?}");
            assert_eq!(
                matcher.find(doc).map(|h| (h.start, h.end, h.id)),
                expected
                    .iter()
                    .map(|&(id, start, end)| (start, end, id))
                    .min()
            );
            assert_eq!(matcher.is_match(doc), !expected.is_empty());
            let mut ids = matcher.match_ids(doc);
            ids.sort_unstable();
            assert_eq!(ids, expected.iter().map(|hit| hit.0).collect::<Vec<_>>());
        }
    }
}

#[test]
fn long_single_view_existence_preserves_ids_and_positions() {
    use matcher_rs::{Matcher, Transform as P};

    let fillers: Vec<_> = ('a'..='z')
        .flat_map(|c| ["lamp", "pond", "yard"].map(move |tail| format!("{c}{tail}")))
        .collect();
    for (flags, needle) in [
        (P::NONE, "anchor"),
        (P::DELETE, "an-ch-or"),
        (P::NORMALIZE, "ANCHOR"),
    ] {
        let mut builder = Matcher::builder()
            .add_literal(901, flags, "anchor")
            .add_literal(17, flags, "bridge");
        for (i, word) in fillers.iter().rev().enumerate() {
            builder = builder.add_literal(1000 + i as u32 * 7, flags, word.as_str());
        }
        let matcher = builder.build().unwrap();
        let mut text = "z".repeat(16384);
        assert!(!matcher.is_match(&text));
        assert_eq!(matcher.find_any(&text), None);
        text.replace_range(4094..4094 + needle.len(), needle);
        assert!(matcher.is_match(&text));
        assert_eq!(matcher.find_any(&text), Some(901));
        text.replace_range(8192..8198, "bridge");
        assert!(matches!(matcher.find_any(&text), Some(901 | 17)));
        let first = matcher.find(&text).unwrap();
        assert_eq!(
            (first.id, first.start, first.end),
            (901, 4094, 4094 + needle.len())
        );
    }
}
