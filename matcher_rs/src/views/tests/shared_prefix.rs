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
fn unchanged_and_changed_prefixes_keep_original_positions() {
    let matcher = Matcher::builder()
        .add_expression(101, P::VARIANT | P::DELETE | P::NORMALIZE, "ab")
        .add_expression(102, P::VARIANT | P::NORMALIZE, "ab")
        .add_expression(103, P::NORMALIZE, "ab")
        .add_expression(104, P::VARIANT | P::DELETE | P::NORMALIZE, "国")
        .add_expression(105, P::VARIANT | P::NORMALIZE, "国")
        .build()
        .unwrap();

    assert_results(&matcher, "ab", &[101, 102, 103], Some((101, 0, 2)));
    assert_results(&matcher, "A-b", &[101], Some((101, 0, 3)));
    assert_results(&matcher, "國", &[104, 105], Some((104, 0, 3)));
    assert_results(&matcher, "國!", &[104, 105], Some((104, 0, 3)));
    assert_results(&matcher, "国", &[104, 105], Some((104, 0, 3)));
    assert_results(&matcher, "nothing", &[], None);
}

#[test]
fn transformed_single_groups_can_beat_an_earlier_raw_result() {
    let matcher = Matcher::builder()
        .add_expression(110, P::NONE, "Q")
        .add_expression(111, P::NORMALIZE, "a")
        .build()
        .unwrap();
    let text = format!("xxＡxxxQ{}", "x".repeat(20_000));
    assert_results(&matcher, &text, &[110, 111], Some((111, 2, 5)));

    // The transformed needle starts before the raw hit and crosses both probes.
    let needle = format!("xxxxxq{}", "z".repeat(1100));
    let matcher = Matcher::builder()
        .add_expression(112, P::NONE, "Q")
        .add_expression(113, P::NORMALIZE, &needle)
        .build()
        .unwrap();
    let text = format!("xxxxxxxxQ{}{}", "z".repeat(1100), "x".repeat(20_000));
    assert_results(&matcher, &text, &[112, 113], Some((113, 3, 1109)));
}

#[test]
fn duplicate_views_preserve_thresholds_guards_and_vetoes() {
    let base = P::VARIANT | P::NORMALIZE;
    let deleted = base | P::DELETE;
    let matcher = Matcher::builder()
        .add_expression(201, deleted, "alpha{2,}~veto")
        .add_expression(202, base, "alpha{2,}~veto")
        .add_expression(203, deleted, r"\bbeta\b")
        .add_expression(204, base, r"\bbeta\b")
        .add_expression(205, deleted, "alpha&omega~veto")
        .add_expression(206, base, "alpha&omega~veto")
        .build()
        .unwrap();

    // Identical views cannot supply two occurrences of a repeated segment.
    assert_results(&matcher, "alpha", &[], None);
    assert_results(&matcher, "alpha alpha", &[201, 202], Some((201, 0, 11)));
    // Deletion creates a match, and its range includes the removed byte.
    assert_results(&matcher, "al-pha alpha", &[201], Some((201, 0, 12)));
    // Raw boundaries can succeed even when deletion joins neighboring words.
    assert_results(&matcher, "beta x", &[203, 204], Some((203, 0, 4)));
    // A veto in the deleted view applies to the rule across all views.
    assert_results(&matcher, "alpha omega ve-to", &[206], Some((206, 0, 11)));
    assert_results(&matcher, "alpha omega veto", &[], None);
}

#[test]
fn alternating_queries_reuse_views_without_leaking_evidence() {
    let long = format!("{}㑮臺灣", "x".repeat(5000));
    for other in [
        P::DELETE | P::NORMALIZE,
        P::VARIANT | P::DELETE | P::NORMALIZE,
    ] {
        let matcher = Matcher::builder()
            .add_expression(0, P::VARIANT | P::NORMALIZE, "𫝈&台湾")
            .add_expression(1, other, "天气&音乐~取消")
            .add_expression(2, other, "天气{2,}")
            .build()
            .unwrap();
        let mut output = matcher.match_ids("㑮臺灣");
        assert_eq!(output[0], 0);
        for _ in 0..3 {
            for (text, ids, first) in [
                ("㑮臺灣", &[0][..], Some((0, 0, 9))),
                ("天气音乐", &[1][..], Some((1, 0, 12))),
                ("天气 天气", &[2][..], Some((2, 0, 13))),
                ("天气音乐取消", &[][..], None),
                ("~~~", &[][..], None),
                ("", &[][..], None),
                ("天气音乐 天气", &[1, 2][..], Some((1, 0, 12))),
                (long.as_str(), &[0][..], Some((0, 5000, 5009))),
            ] {
                assert_results(&matcher, text, ids, first);
                output.truncate(1);
                matcher.match_ids_into(text, &mut output);
                assert_eq!(output[0], 0);
                let mut appended: Vec<_> = output[1..].to_vec();
                appended.sort_unstable();
                assert_eq!(appended, ids, "{text:?}");
            }
        }
    }
}

#[test]
fn normalized_companion_and_unicode_fallback_keep_positions() {
    let matcher = Matcher::builder()
        .add_expression(301, P::NORMALIZE, "alpha")
        .add_expression(302, P::NORMALIZE, "beta")
        .add_expression(303, P::NORMALIZE, "gamma")
        .add_expression(304, P::NORMALIZE, "ffi")
        .add_expression(305, P::DELETE | P::NORMALIZE, "alpha")
        .add_expression(306, P::DELETE | P::NORMALIZE, "ffi")
        .build()
        .unwrap();

    assert_results(&matcher, "ALPHA", &[301, 305], Some((301, 0, 5)));
    assert_results(&matcher, "A-LPHA", &[305], Some((305, 0, 6)));
    // Normalization expands one source scalar into three ASCII letters.
    assert_results(&matcher, "ﬃ", &[304, 306], Some((304, 0, 3)));
    assert_results(&matcher, "😀 ALPHA", &[301, 305], Some((301, 5, 10)));
    assert_results(&matcher, "βeta", &[], None);
}

#[test]
fn delete_only_without_companion_keeps_unchanged_view() {
    let matcher = Matcher::builder()
        .add_expression(401, P::DELETE, "xHELLOx")
        .build()
        .unwrap();
    assert_results(&matcher, "xHELLOx", &[401], Some((401, 0, 7)));
}

#[test]
fn shared_stages_preserve_rule_evidence_and_positions() {
    let rules = [
        (P::VARIANT | P::NORMALIZE, 10, "alpha&omega~veto"),
        (P::VARIANT | P::ROMANIZE, 20, "alpha&omega~veto"),
        (P::VARIANT | P::EMOJI, 30, "alpha{2,}"),
        (P::VARIANT | P::DELETE | P::NORMALIZE, 40, "ab&a-b"),
        (P::NORMALIZE | P::ROMANIZE, 50, "alpha&omega~veto"),
        (P::NORMALIZE | P::EMOJI, 60, "alpha{2,}"),
        (P::NONE, 70, "omega~veto"),
    ];
    let combined = rules
        .iter()
        .fold(Matcher::builder(), |b, &(p, id, word)| {
            b.add_expression(id, p, word)
        })
        .build()
        .unwrap();
    let singles: Vec<_> = rules
        .iter()
        .map(|&(p, id, word)| {
            Matcher::builder()
                .add_expression(id, p, word)
                .build()
                .unwrap()
        })
        .collect();

    for text in [
        "",
        "國 alpha omega",
        "alpha alpha omega veto",
        "中a-b",
        "國體龍臺 alpha omega alpha",
        "nothing",
    ] {
        let expected: Vec<_> = singles
            .iter()
            .filter(|m| m.is_match(text))
            .map(|m| m.match_ids(text)[0])
            .collect();
        let mut actual: Vec<_> = combined.match_ids(text);
        actual.sort_unstable();
        assert_eq!(actual, expected, "{text:?}");
        assert_eq!(combined.is_match(text), !expected.is_empty());
        assert_eq!(combined.find_any(text).is_some(), !expected.is_empty());
        let first = singles
            .iter()
            .zip(rules.iter())
            .filter_map(|(m, &(_, id, _))| {
                let hit = m.find(text)?;
                Some((hit.start, hit.end, id))
            })
            .min();
        assert_eq!(
            combined.find(text).map(|hit| (hit.start, hit.end, hit.id)),
            first,
            "{text:?}"
        );
        let mut positions: Vec<_> = combined.find_all(text).into_iter().map(|h| h.id).collect();
        positions.sort_unstable();
        assert_eq!(positions, expected, "{text:?}");
    }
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

#[test]
fn first_window_hit_precedes_later_local_hit() {
    let matcher = Matcher::builder()
        .add_expression(904, P::NORMALIZE, "ab")
        .build()
        .unwrap();
    let prefix = format!("ﬀ{}", "x".repeat(8191 - "ﬀ".len()));
    let text = format!("{prefix}abxxab{}", "x".repeat(9000));
    assert_results(&matcher, &text, &[904], Some((904, 8191, 8193)));
}

#[test]
fn window_positions_include_expansions_and_deleted_source() {
    let matcher = Matcher::builder()
        .add_expression(905, P::NORMALIZE, "fi")
        .build()
        .unwrap();
    let prefix = format!("ﬀ{}", "x".repeat(9000));
    let text = format!("{prefix}ﬃ{}", "x".repeat(9000));
    // The match starts inside the expansion of one source scalar.
    assert_results(
        &matcher,
        &text,
        &[905],
        Some((905, prefix.len(), prefix.len() + "ﬃ".len())),
    );

    let matcher = Matcher::builder()
        .add_expression(906, P::EMOJI, "ab")
        .build()
        .unwrap();
    let prefix = format!("🔥{}{}", "x".repeat(9000), "\u{fe0f}".repeat(4000));
    let text = format!("{prefix}a{}b{}", "\u{fe0f}".repeat(4000), "x".repeat(9000));
    assert_results(
        &matcher,
        &text,
        &[906],
        Some((
            906,
            prefix.len(),
            prefix.len() + 2 + 4000 * "\u{fe0f}".len(),
        )),
    );
}

#[test]
fn window_positions_after_sparse_raw_tail() {
    let matcher = Matcher::builder()
        .add_expression(907, P::NORMALIZE, "needle")
        .build()
        .unwrap();
    let prefix = format!("ﬀ{}", "x".repeat(50_000));
    let text = format!("{prefix}needle");
    assert_results(
        &matcher,
        &text,
        &[907],
        Some((907, prefix.len(), text.len())),
    );
}

#[test]
fn reverse_projection_skips_ascii_before_nonmapped_scalar() {
    let matcher = Matcher::builder()
        .add_expression(908, P::NORMALIZE, "fi")
        .build()
        .unwrap();
    let prefix = format!("ﬀ{}", "x".repeat(9000));
    let padding = 16384 - prefix.len() - "ﬃ".len() - "𐀀".len();
    let text = format!("{prefix}ﬃ{}𐀀{}", "x".repeat(padding), "x".repeat(100));
    assert_results(
        &matcher,
        &text,
        &[908],
        Some((908, prefix.len(), prefix.len() + "ﬃ".len())),
    );
}

#[test]
fn first_literal_prefix_preserves_crossing_winners() {
    let matcher = Matcher::builder()
        .add_expression(1001, P::NORMALIZE, "abcdef")
        .add_expression(1002, P::NORMALIZE, "cd")
        .build()
        .unwrap();
    for cut in [64, 1024] {
        let prefix = format!("ﬀ{}", "x".repeat(cut - 5 - "ﬀ".len()));
        let text = format!("{prefix}ABCDEF{}", "x".repeat(20_480));
        assert_results(
            &matcher,
            &text,
            &[1001, 1002],
            Some((1001, cut - 5, cut + 1)),
        );
    }
}

#[test]
fn first_literal_prefix_preserves_projected_rule_ties() {
    let matcher = Matcher::builder()
        .add_expression(1011, P::NORMALIZE, "fi")
        .add_expression(1012, P::NORMALIZE, "ffi")
        .build()
        .unwrap();
    let text = format!("ﬃ{}", "x".repeat(20_480));
    assert_results(&matcher, &text, &[1011, 1012], Some((1011, 0, 3)));
}

#[test]
fn first_literal_prefix_preserves_winners_across_groups() {
    let matcher = Matcher::builder()
        .add_expression(1021, P::NONE, "bc")
        .add_expression(1022, P::NORMALIZE, "abc")
        .add_expression(1023, P::NORMALIZE, "never")
        .build()
        .unwrap();
    let text = format!("Abc{}", "x".repeat(20_480));
    assert_results(&matcher, &text, &[1021, 1022], Some((1022, 0, 3)));

    let raw = format!("A{}Z", "x".repeat(70));
    let normalized = format!("a{}", "x".repeat(65));
    let matcher = Matcher::builder()
        .add_expression(1031, P::NONE, &raw)
        .add_expression(1032, P::NORMALIZE, &normalized)
        .add_expression(1033, P::NORMALIZE, "never")
        .build()
        .unwrap();
    let text = format!("{raw}{}", "x".repeat(20_480));
    assert_results(&matcher, &text, &[1031, 1032], Some((1032, 0, 66)));
}

#[test]
fn first_literal_prefix_handles_shrunken_projection() {
    let pipeline = P::DELETE | P::NORMALIZE;
    let matcher = Matcher::builder()
        .add_expression(1041, pipeline, "abcde")
        .add_expression(1042, pipeline, "b")
        .build()
        .unwrap();
    let text = format!("{}A-B-CDE{}", "-".repeat(61), "x".repeat(20_480));
    assert_results(&matcher, &text, &[1041, 1042], Some((1041, 61, 68)));
}

#[test]
fn first_literal_prefix_rounds_down_at_utf8_boundary() {
    let mut builder = Matcher::builder()
        .add_expression(1051, P::NORMALIZE, "abcdeffiz")
        .add_expression(1052, P::NORMALIZE, "cd");
    for id in 0..64 {
        builder = builder.add_expression(1100 + id, P::NORMALIZE, format!("unusedword{id:02}"));
    }
    let matcher = builder.build().unwrap();
    // The scalar spans bytes 1023..1026, so the probe ends at 1023.
    let text = format!("{}ABCDEﬃZ{}", "x".repeat(1018), "x".repeat(20_480));
    assert_eq!(text.floor_char_boundary(1024), 1023);
    assert_results(&matcher, &text, &[1051, 1052], Some((1051, 1018, 1027)));
}

#[test]
fn literal_groups_continue_after_an_early_complete_group() {
    let matcher = Matcher::builder()
        .add_expression(1201, P::NONE, "alpha")
        .add_expression(1202, P::NONE, "beta")
        .add_expression(1203, P::NORMALIZE, "gamma")
        .add_expression(1204, P::NORMALIZE, "delta")
        .add_expression(1205, P::ROMANIZE, "omega")
        .build()
        .unwrap();
    let text = format!("alpha beta GAMMA DELTA {}omega", "x".repeat(4096));
    let ids: Vec<_> = matcher.find_all(&text).into_iter().map(|h| h.id).collect();
    assert_eq!(ids, [1201, 1202, 1203, 1204, 1205]);
    let mut output = matcher.match_ids("alpha");
    matcher.match_ids_into(&text, &mut output);
    let mut appended: Vec<_> = output.iter().skip(1).copied().collect();
    assert_eq!(output[0], 1201);
    appended.sort_unstable();
    assert_eq!(appended, ids);
}

#[test]
fn transformed_literal_prefix_preserves_order_and_crossing_hits() {
    let matcher = Matcher::builder()
        .add_expression(1211, P::NORMALIZE, "alpha")
        .add_expression(1212, P::NORMALIZE, "ffi")
        .add_expression(1213, P::NORMALIZE, "beta")
        .build()
        .unwrap();
    let text = format!("ALPHA{}ﬃ beta alpha{}", "x".repeat(58), "x".repeat(4096));
    assert_eq!(text.floor_char_boundary(64), 63);
    let ids: Vec<_> = matcher.find_all(&text).into_iter().map(|h| h.id).collect();
    assert_eq!(ids, [1211, 1212, 1213]);
}

#[test]
fn general_groups_preserve_thresholds_and_late_vetoes() {
    let matcher = Matcher::builder()
        .add_expression(1221, P::NORMALIZE, "alpha{2,}~veto")
        .add_expression(1222, P::ROMANIZE, "omega&delta")
        .build()
        .unwrap();
    let gap = "x".repeat(4096);
    let text = format!("alpha alpha {gap} omega delta");
    assert_results(&matcher, &text, &[1221, 1222], Some((1221, 0, 11)));
    let vetoed = format!("{text} {gap} VETO");
    assert_results(&matcher, &vetoed, &[1222], Some((1222, 4109, 4120)));
    assert_results(&matcher, "alpha omega delta", &[1222], Some((1222, 6, 17)));
}
