use matcher_rs::{ProcessType as P, SimpleMatcher};

fn assert_results(
    matcher: &SimpleMatcher,
    text: &str,
    ids: &[u32],
    first: Option<(u32, usize, usize)>,
) {
    let mut actual: Vec<_> = matcher
        .process(text)
        .iter()
        .map(|hit| hit.word_id)
        .collect();
    actual.sort_unstable();
    assert_eq!(actual, ids, "{text:?}");
    assert_eq!(matcher.is_match(text), !ids.is_empty(), "{text:?}");
    assert_eq!(
        matcher.find_match(text).is_some(),
        !ids.is_empty(),
        "{text:?}"
    );
    assert_eq!(
        matcher
            .find_first_match(text)
            .map(|hit| (hit.result.word_id, hit.start, hit.end)),
        first,
        "{text:?}"
    );
    let mut callbacks = Vec::new();
    matcher.for_each_match(text, |hit| {
        callbacks.push(hit.word_id);
        false
    });
    callbacks.sort_unstable();
    assert_eq!(callbacks, ids, "{text:?}");
}

#[test]
fn unchanged_and_changed_prefixes_keep_original_positions() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::VARIANT_NORM | P::DELETE | P::NORMALIZE, 101, "ab")
        .add_word(P::VARIANT_NORM | P::NORMALIZE, 102, "ab")
        .add_word(P::NORMALIZE, 103, "ab")
        .add_word(P::VARIANT_NORM | P::DELETE | P::NORMALIZE, 104, "国")
        .add_word(P::VARIANT_NORM | P::NORMALIZE, 105, "国")
        .build()
        .unwrap();

    assert_results(&matcher, "ab", &[101, 102, 103], Some((103, 0, 2)));
    assert_results(&matcher, "A-b", &[101], Some((101, 0, 3)));
    assert_results(&matcher, "國", &[104, 105], Some((105, 0, 3)));
    assert_results(&matcher, "國!", &[104, 105], Some((105, 0, 3)));
    assert_results(&matcher, "国", &[104, 105], Some((105, 0, 3)));
    assert_results(&matcher, "nothing", &[], None);
}

#[test]
fn transformed_single_groups_can_beat_an_earlier_raw_result() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NONE, 110, "Q")
        .add_word(P::NORMALIZE, 111, "a")
        .build()
        .unwrap();
    let text = format!("xxＡxxxQ{}", "x".repeat(20_000));
    assert_results(&matcher, &text, &[110, 111], Some((111, 2, 5)));

    // The transformed needle starts before the raw hit and crosses both probes.
    let needle = format!("xxxxxq{}", "z".repeat(1100));
    let matcher = SimpleMatcher::builder()
        .add_word(P::NONE, 112, "Q")
        .add_word(P::NORMALIZE, 113, &needle)
        .build()
        .unwrap();
    let text = format!("xxxxxxxxQ{}{}", "z".repeat(1100), "x".repeat(20_000));
    assert_results(&matcher, &text, &[112, 113], Some((113, 3, 1109)));
}

#[test]
fn duplicate_views_preserve_thresholds_guards_and_vetoes() {
    let base = P::VARIANT_NORM | P::NORMALIZE;
    let deleted = base | P::DELETE;
    let matcher = SimpleMatcher::builder()
        .add_word(deleted, 201, "alpha&alpha~veto")
        .add_word(base, 202, "alpha&alpha~veto")
        .add_word(deleted, 203, r"\bbeta\b")
        .add_word(base, 204, r"\bbeta\b")
        .add_word(deleted, 205, "alpha&omega~veto")
        .add_word(base, 206, "alpha&omega~veto")
        .build()
        .unwrap();

    // Identical views cannot supply two occurrences of a repeated segment.
    assert_results(&matcher, "alpha", &[], None);
    assert_results(&matcher, "alpha alpha", &[201, 202], Some((202, 0, 11)));
    // Deletion creates a match, and its range includes the removed byte.
    assert_results(&matcher, "al-pha alpha", &[201], Some((201, 0, 12)));
    // Raw boundaries can succeed even when deletion joins neighboring words.
    assert_results(&matcher, "beta x", &[203, 204], Some((204, 0, 4)));
    // A veto in the deleted view applies to the rule across all views.
    assert_results(&matcher, "alpha omega ve-to", &[206], Some((206, 0, 11)));
    assert_results(&matcher, "alpha omega veto", &[], None);
}

#[test]
fn alternating_queries_reuse_views_without_leaking_evidence() {
    let long = format!("{}㑮臺灣", "x".repeat(5000));
    for other in [
        P::DELETE | P::NORMALIZE,
        P::VARIANT_NORM | P::DELETE | P::NORMALIZE,
    ] {
        let matcher = SimpleMatcher::builder()
            .add_word(P::VARIANT_NORM | P::NORMALIZE, 0, "𫝈&台湾")
            .add_word(other, 1, "天气&音乐~取消")
            .add_word(other, 2, "天气&天气")
            .build()
            .unwrap();
        let mut output = matcher.process("㑮臺灣");
        assert_eq!(output[0].word_id, 0);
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
                matcher.process_into(text, &mut output);
                assert_eq!(output[0].word_id, 0);
                let mut appended: Vec<_> = output[1..].iter().map(|hit| hit.word_id).collect();
                appended.sort_unstable();
                assert_eq!(appended, ids, "{text:?}");
            }
        }
    }
}

#[test]
fn normalized_companion_and_unicode_fallback_keep_positions() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 301, "alpha")
        .add_word(P::NORMALIZE, 302, "beta")
        .add_word(P::NORMALIZE, 303, "gamma")
        .add_word(P::NORMALIZE, 304, "ffi")
        .add_word(P::DELETE | P::NORMALIZE, 305, "alpha")
        .add_word(P::DELETE | P::NORMALIZE, 306, "ffi")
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
    let matcher = SimpleMatcher::builder()
        .add_word(P::DELETE, 401, "xHELLOx")
        .build()
        .unwrap();
    assert_results(&matcher, "xHELLOx", &[401], Some((401, 0, 7)));
}

#[test]
fn shared_stages_preserve_rule_evidence_and_callbacks() {
    let rules = [
        (P::VARIANT_NORM | P::NORMALIZE, 10, "alpha&omega~veto"),
        (P::VARIANT_NORM | P::ROMANIZE, 20, "alpha&omega~veto"),
        (P::VARIANT_NORM | P::EMOJI_NORM, 30, "alpha&alpha"),
        (P::VARIANT_NORM | P::DELETE | P::NORMALIZE, 40, "ab&a-b"),
        (P::NORMALIZE | P::ROMANIZE, 50, "alpha&omega~veto"),
        (P::NORMALIZE | P::EMOJI_NORM, 60, "alpha&alpha"),
        (P::NONE, 70, "omega~veto"),
    ];
    let combined = rules
        .iter()
        .fold(SimpleMatcher::builder(), |b, &(p, id, word)| {
            b.add_word(p, id, word)
        })
        .build()
        .unwrap();
    let singles: Vec<_> = rules
        .iter()
        .map(|&(p, id, word)| {
            SimpleMatcher::builder()
                .add_word(p, id, word)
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
            .map(|m| m.process(text)[0].word_id)
            .collect();
        let mut actual: Vec<_> = combined.process(text).iter().map(|r| r.word_id).collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{text:?}");
        assert_eq!(combined.is_match(text), !expected.is_empty());
        assert_eq!(combined.find_match(text).is_some(), !expected.is_empty());
        let first = singles
            .iter()
            .zip(rules.iter())
            .filter_map(|(m, &(p, id, _))| {
                let hit = m.find_first_match(text)?;
                Some((hit.start, hit.end, p.bits(), id))
            })
            .min();
        assert_eq!(
            combined
                .find_first_match(text)
                .map(|hit| (hit.start, hit.end, hit.result.word_id)),
            first.map(|(start, end, _, id)| (start, end, id)),
            "{text:?}"
        );
        let mut callback = Vec::new();
        combined.for_each_match(text, |hit| {
            callback.push(hit.word_id);
            false
        });
        callback.sort_unstable();
        assert_eq!(callback, expected, "{text:?}");
    }
}

#[test]
fn transformed_literals_at_source_chunk_boundaries() {
    use matcher_rs::text_process;

    let long_needle = "q".repeat(129);
    let roman_char = text_process(P::ROMANIZE_CHAR, "中q").trim().to_owned();
    for (process, needle, source, dense) in [
        (P::ROMANIZE, "zhongq", "中q", "界"),
        (P::ROMANIZE_CHAR, roman_char.as_str(), "中q", "界"),
        (P::EMOJI_NORM, "fireq", "🔥q", "🔥"),
        (P::VARIANT_NORM, "国台", "國臺", "體"),
        (P::NORMALIZE, "ffiffi", "ﬃﬃ", "ﬀ"),
        (P::NORMALIZE, "a", "Ａ", "ﬀ"),
        (
            P::NORMALIZE,
            long_needle.as_str(),
            long_needle.as_str(),
            "ﬀ",
        ),
    ] {
        assert!(text_process(process, source).contains(needle));
        assert_eq!(text_process(process, needle), needle);
        let matcher = SimpleMatcher::builder()
            .add_word(process, 901, needle)
            .build()
            .unwrap();

        for offset in [8192, 16384]
            .into_iter()
            .flat_map(|cut| (cut - 4)..=(cut + 2))
        {
            let dense_prefix = dense.repeat(24);
            let prefix = format!("{dense_prefix}{}", "x".repeat(offset - dense_prefix.len()));
            assert!(!text_process(process, &prefix).contains(needle));
            for present in [false, true] {
                let inserted = if present { source } else { "x" };
                let text = format!("{prefix}{inserted} {}", "x".repeat(20_480));
                let expected = text_process(process, &text).contains(needle);
                assert_eq!(expected, present, "{process:?} at {offset}");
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
    use matcher_rs::text_process;

    let matcher = SimpleMatcher::builder()
        .add_word(P::EMOJI_NORM, 902, "ab")
        .build()
        .unwrap();
    let text = format!("{}xxxa{}b", "🔥".repeat(4095), "\u{fe0f}".repeat(12000));
    assert!(text_process(P::EMOJI_NORM, &text).ends_with("ab"));
    assert_results(&matcher, &text, &[902], Some((902, 16383, text.len())));

    let matcher = SimpleMatcher::builder()
        .add_word(P::EMOJI_NORM, 903, "axb")
        .build()
        .unwrap();
    let text = format!(
        "{}xxxa{}x{}b",
        "🔥".repeat(4095),
        "\u{fe0f}".repeat(5461),
        "\u{fe0f}".repeat(6000)
    );
    assert!(text_process(P::EMOJI_NORM, &text).ends_with("axb"));
    assert_results(&matcher, &text, &[903], Some((903, 16383, text.len())));
}

#[test]
fn first_window_hit_precedes_later_local_hit() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 904, "ab")
        .build()
        .unwrap();
    let prefix = format!("ﬀ{}", "x".repeat(8191 - "ﬀ".len()));
    let text = format!("{prefix}abxxab{}", "x".repeat(9000));
    assert_results(&matcher, &text, &[904], Some((904, 8191, 8193)));
}

#[test]
fn window_positions_include_expansions_and_deleted_source() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 905, "fi")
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

    let matcher = SimpleMatcher::builder()
        .add_word(P::EMOJI_NORM, 906, "ab")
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
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 907, "needle")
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
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 908, "fi")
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
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 1001, "abcdef")
        .add_word(P::NORMALIZE, 1002, "cd")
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
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 1011, "fi")
        .add_word(P::NORMALIZE, 1012, "ffi")
        .build()
        .unwrap();
    let text = format!("ﬃ{}", "x".repeat(20_480));
    assert_results(&matcher, &text, &[1011, 1012], Some((1011, 0, 3)));
}

#[test]
fn first_literal_prefix_preserves_winners_across_groups() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NONE, 1021, "bc")
        .add_word(P::NORMALIZE, 1022, "abc")
        .add_word(P::NORMALIZE, 1023, "never")
        .build()
        .unwrap();
    let text = format!("Abc{}", "x".repeat(20_480));
    assert_results(&matcher, &text, &[1021, 1022], Some((1022, 0, 3)));

    let raw = format!("A{}Z", "x".repeat(70));
    let normalized = format!("a{}", "x".repeat(65));
    let matcher = SimpleMatcher::builder()
        .add_word(P::NONE, 1031, &raw)
        .add_word(P::NORMALIZE, 1032, &normalized)
        .add_word(P::NORMALIZE, 1033, "never")
        .build()
        .unwrap();
    let text = format!("{raw}{}", "x".repeat(20_480));
    assert_results(&matcher, &text, &[1031, 1032], Some((1032, 0, 66)));
}

#[test]
fn first_literal_prefix_handles_shrunken_projection() {
    let pipeline = P::DELETE | P::NORMALIZE;
    let matcher = SimpleMatcher::builder()
        .add_word(pipeline, 1041, "abcde")
        .add_word(pipeline, 1042, "b")
        .build()
        .unwrap();
    let text = format!("{}A-B-CDE{}", "-".repeat(61), "x".repeat(20_480));
    assert_results(&matcher, &text, &[1041, 1042], Some((1041, 61, 68)));
}

#[test]
fn first_literal_prefix_rounds_down_at_utf8_boundary() {
    let mut builder = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 1051, "abcdeffiz")
        .add_word(P::NORMALIZE, 1052, "cd");
    for id in 0..64 {
        builder = builder.add_word(P::NORMALIZE, 1100 + id, format!("unusedword{id:02}"));
    }
    let matcher = builder.build().unwrap();
    // The scalar spans bytes 1023..1026, so the probe ends at 1023.
    let text = format!("{}ABCDEﬃZ{}", "x".repeat(1018), "x".repeat(20_480));
    assert_eq!(text.floor_char_boundary(1024), 1023);
    assert_results(&matcher, &text, &[1051, 1052], Some((1051, 1018, 1027)));
}

#[test]
fn literal_groups_continue_after_an_early_complete_group() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NONE, 1201, "alpha")
        .add_word(P::NONE, 1202, "beta")
        .add_word(P::NORMALIZE, 1203, "gamma")
        .add_word(P::NORMALIZE, 1204, "delta")
        .add_word(P::ROMANIZE, 1205, "omega")
        .build()
        .unwrap();
    let text = format!("alpha beta GAMMA DELTA {}omega", "x".repeat(4096));
    let mut ids = Vec::new();
    assert!(!matcher.for_each_match(&text, |hit| {
        ids.push(hit.word_id);
        false
    }));
    assert_eq!(ids, [1201, 1202, 1203, 1204, 1205]);
    let mut stopped = Vec::new();
    assert!(matcher.for_each_match(&text, |hit| {
        stopped.push(hit.word_id);
        hit.word_id == 1203
    }));
    assert_eq!(stopped, [1201, 1202, 1203]);
    let mut output = matcher.process("alpha");
    matcher.process_into(&text, &mut output);
    let mut appended: Vec<_> = output.iter().skip(1).map(|hit| hit.word_id).collect();
    assert_eq!(output[0].word_id, 1201);
    appended.sort_unstable();
    assert_eq!(appended, ids);
}

#[test]
fn transformed_literal_prefix_preserves_order_and_crossing_hits() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 1211, "alpha")
        .add_word(P::NORMALIZE, 1212, "ffi")
        .add_word(P::NORMALIZE, 1213, "beta")
        .build()
        .unwrap();
    let text = format!("ALPHA{}ﬃ beta alpha{}", "x".repeat(58), "x".repeat(4096));
    assert_eq!(text.floor_char_boundary(64), 63);
    let mut ids = Vec::new();
    matcher.for_each_match(&text, |hit| {
        ids.push(hit.word_id);
        false
    });
    assert_eq!(ids, [1211, 1212, 1213]);
}

#[test]
fn general_groups_preserve_thresholds_and_late_vetoes() {
    let matcher = SimpleMatcher::builder()
        .add_word(P::NORMALIZE, 1221, "alpha&alpha~veto")
        .add_word(P::ROMANIZE, 1222, "omega&delta")
        .build()
        .unwrap();
    let gap = "x".repeat(4096);
    let text = format!("alpha alpha {gap} omega delta");
    assert_results(&matcher, &text, &[1221, 1222], Some((1221, 0, 11)));
    let vetoed = format!("{text} {gap} VETO");
    assert_results(&matcher, &vetoed, &[1222], Some((1222, 4109, 4120)));
    assert_results(&matcher, "alpha omega delta", &[1222], Some((1222, 6, 17)));
}
