use super::*;

#[test]
fn ascii_delete_preserves_source_ranges_across_blocks_and_tails() {
    for mask in 0u16..256 {
        let block: String = (0..8)
            .map(|lane| if mask & (1 << lane) != 0 { 'A' } else { '-' })
            .collect();
        for tail in 0..8 {
            let source = format!("x!{}{}", block.repeat(16), &"y!B?c:1"[..tail]);
            let retained: Vec<_> = source
                .bytes()
                .enumerate()
                .filter(|(_, byte)| byte.is_ascii_alphanumeric())
                .collect();
            let expected: String = retained.iter().map(|&(_, b)| char::from(b)).collect();
            let view = Transform::DELETE.projected(&source);
            assert_eq!(view.text, expected);
            let folded = view.transform(&NORMALIZE);
            let folded = folded.as_ref().unwrap_or(&view);
            assert_eq!(folded.text, expected.to_ascii_lowercase());
            for start in 0..retained.len() {
                let end = (start + 10).min(retained.len());
                let original = retained[start].0..retained[end - 1].0 + 1;
                assert_eq!(view.original(start..end), original);
                assert_eq!(folded.original(start..end), original);
            }
        }
    }
    assert!(
        Transform::DELETE
            .projected(&"!".repeat(128))
            .text
            .is_empty()
    );
}

#[test]
fn projected_intervals_keep_their_source_at_shared_edges() {
    let view = Transform::NORMALIZE.projected("xßﬃy");
    assert_eq!(view.text, "xssffiy");
    assert_eq!(view.original(1..1), 1..1);
    assert_eq!(view.original(1..3), 1..3);
    assert_eq!(view.original(2..3), 1..3);
    assert_eq!(view.original(2..4), 1..6);
    assert_eq!(view.original(4..6), 3..6);
    assert_eq!(view.original(6..7), 6..7);
}

#[test]
fn composed_spans_track_copies_and_partial_syllables_across_deletions() {
    let pipeline = Transform::DELETE | Transform::ROMANIZE_COMPACT;
    let view = pipeline.projected("a!!中-b国c");
    assert_eq!(view.text, "azhongbguoc");
    assert_eq!(view.original(2..4), 3..6);
    assert_eq!(view.original(5..8), 3..11);
    assert_eq!(view.original(6..7), 7..8);
    assert_eq!(view.original(10..11), 11..12);
}

#[test]
fn romanize_dense_spans_preserve_source_ranges() {
    let pieces: Vec<_> = std::iter::once("🙂")
        .chain(["a", "中", "b", "国", "c", "文", "d", "字"].repeat(6))
        .collect();
    let source = pieces.concat();
    for pipeline in [Transform::ROMANIZE, Transform::ROMANIZE_COMPACT] {
        let view = pipeline.projected(&source);
        assert!(view.spans.len() > 16);
        let mut expected = String::new();
        let mut ranges = Vec::new();
        let mut source_start = 0;
        for piece in &pieces {
            let transformed = pipeline.apply(piece);
            assert!(!transformed.is_empty());
            let view_start = expected.len();
            if pipeline == Transform::ROMANIZE && transformed != *piece {
                expected.push(' ');
                expected.push_str(&transformed);
                if source_start + piece.len() < source.len() {
                    expected.push(' ');
                }
            } else {
                expected.push_str(&transformed);
            }
            let source_end = source_start + piece.len();
            ranges.push((view_start..expected.len(), source_start..source_end));
            source_start = source_end;
        }
        assert_eq!(view.text, expected);
        for (projected, original) in &ranges {
            assert_eq!(view.original(projected.clone()), *original);
        }
        for (first, last) in [(0, 1), (1, 24), (23, 25), (25, 48)] {
            assert_eq!(
                view.original(ranges[first].0.start..ranges[last].0.end),
                ranges[first].1.start..ranges[last].1.end
            );
        }
    }
}

#[test]
fn resume_preserves_equal_width_scalars_and_tracks_deletions_and_expansions() {
    for (original, offset, pipeline) in [
        ("臺臺臺臺", 6, Transform::VARIANT),
        ("~~x~y", 2, Transform::DELETE),
        ("ΣΣﬃz", 4, Transform::NORMALIZE),
    ] {
        let prefix = Projected::new(&original[..offset]);
        let stage = pipeline.stages().next().unwrap();
        let mut resumed = prefix.transform(stage).unwrap_or(prefix);
        resumed.resume_one_stage(pipeline, original, offset);
        let full = pipeline.projected(original);
        assert_eq!(resumed.text, full.text);
        assert_eq!(resumed.has_identity_offsets(), full.has_identity_offsets());
        for start in 0..resumed.text.len() {
            for end in start + 1..=resumed.text.len() {
                assert_eq!(resumed.original(start..end), full.original(start..end));
            }
        }
    }
}

#[test]
fn resume_normalize_keeps_ascii_suffix_compact() {
    for (original, offset) in [("abcDE", 3), ("ABcDE", 3), ("AﬃBC", 4), ("ＡbCD", 4)] {
        let prefix = Projected::new(&original[..offset]);
        let mut resumed = prefix.transform(&NORMALIZE).unwrap_or(prefix);
        let prefix_spans = resumed.spans.len();
        resumed.resume_one_stage(Transform::NORMALIZE, original, offset);
        let full = Transform::NORMALIZE.projected(original);
        assert_eq!(resumed.text, full.text);
        if prefix_spans == 0 {
            assert!(resumed.has_identity_offsets());
        } else {
            assert_eq!(resumed.spans.len(), prefix_spans + 1);
            assert!(resumed.spans.last().unwrap().copied);
        }
        for start in 0..resumed.text.len() {
            for end in start + 1..=resumed.text.len() {
                assert_eq!(resumed.original(start..end), full.original(start..end));
            }
        }
    }

    let original = "abcdef";
    let mut prefix = Projected::new(&original[..3]);
    prefix.resume_one_stage(Transform::NORMALIZE, original, 3);
    assert!(matches!(prefix.text, Cow::Borrowed(_)));
    assert!(prefix.has_identity_offsets());
}

#[test]
fn cached_projections_preserve_ranges_and_bound_storage() {
    let pipeline = Transform::VARIANT | Transform::DELETE | Transform::NORMALIZE;
    let small = "㑮~臺ＡＢＣ😀".repeat(8);
    let large = "㑮~臺ＡＢＣ😀".repeat(2048);
    assert!(large.len() > CACHE_BYTES);
    let mut buffer = ProjectionBuffer::default();
    for text in [
        small.as_str(),
        large.as_str(),
        "unchanged",
        "",
        "~~~",
        &small,
    ] {
        for pipeline in [pipeline, Transform::DELETE, Transform::NORMALIZE] {
            let fresh = pipeline.projected(text);
            let cached = pipeline.projected_with(text, &mut buffer);
            assert_eq!(cached.text, fresh.text);
            let boundaries: Vec<_> = cached
                .text
                .char_indices()
                .map(|(offset, _)| offset)
                .chain(std::iter::once(cached.text.len()))
                .collect();
            for (i, &start) in boundaries.iter().enumerate().step_by(31) {
                if let Some(&end) = boundaries.get(i + 1) {
                    assert_eq!(cached.original(start..end), fresh.original(start..end));
                }
            }
            cached.recycle(&mut buffer);
            for text in [&buffer.text.primary, &buffer.text.spare] {
                assert!(text.is_empty() && text.capacity() <= CACHE_BYTES);
            }
            for spans in [&buffer.spans, &buffer.spare] {
                assert!(spans.is_empty() && spans.capacity() <= CACHE_SPANS);
            }
        }
    }
    let capacities = |buffer: &ProjectionBuffer| {
        (
            buffer.text.primary.capacity(),
            buffer.text.spare.capacity(),
            buffer.spans.capacity(),
            buffer.spare.capacity(),
        )
    };
    let retained = capacities(&buffer);
    let _ = buffer.take(CACHE_BYTES + 1, &ROMANIZE);
    assert_eq!(capacities(&buffer), retained);
}

#[test]
fn compact_projection_preserves_ranges_cuts_and_ordinary_coverage() {
    use crate::views::ASCII_STAGES;
    let mut buffer = ProjectionBuffer::default();
    for (text, expected_coverage) in [
        ("雪Ａß--ﬃﬃb", true),
        ("雪，tail more bc late", true),
        ("-A!b..C™Ｄ", false),
        ("™", false),
        ("aß・ｂ", true),
        ("ΣﬃΣ-ß-Σ", true),
        ("a---", true),
        ("", true),
    ] {
        let mut covers = true;
        let view = Projected::compact_normalized(ASCII_STAGES, text, &mut buffer, &mut covers);
        let base = Projected::new(text);
        let full = base.then(ASCII_STAGES, &mut buffer).unwrap_or(base);
        assert_eq!(view.text, full.text);
        assert_eq!(covers, expected_coverage, "{text}");
        covers = true;
        let mut cuts = Vec::new();
        let flat = ASCII_STAGES.compact_with_gaps(text, &mut buffer.text, &mut covers, |at| {
            cuts.push(at);
        });
        assert_eq!(flat, full.text);
        assert_eq!(covers, expected_coverage);
        {
            let mut gap = view.gap_test();
            let mut boundaries = vec![0];
            for (at, ch) in flat.char_indices() {
                let end = at + ch.len_utf8();
                for &start in &boundaries {
                    let range = start..end;
                    assert_eq!(view.original(range.clone()), full.original(range.clone()));
                    let expected = cuts.iter().any(|&cut| start < cut && cut < end);
                    assert_eq!(gap(&range), expected, "{text} {range:?}");
                    if view.copied(&range) {
                        assert!(!expected);
                        assert_eq!(view.original(range.clone()).len(), range.len());
                    }
                }
                boundaries.push(end);
            }
        }
        buffer.text.recycle(flat);
        view.recycle(&mut buffer);
    }
}

#[test]
fn packed_endpoints_cover_last_u16_byte_and_recycle_only_small_buffers() {
    use crate::views::ASCII_STAGES;
    let mut buffer = ProjectionBuffer::default();
    for len in [1, 7, 64, 127, 128, 129, 1024, 65535, 65536, 64] {
        let text = format!("-{}", "z.X7".repeat(len / 4 + 1));
        let text = &text[..len];
        for pipeline in [
            Transform::DELETE,
            ASCII_STAGES,
            ASCII_STAGES | Transform::VARIANT | Transform::DIACRITIC,
            Transform::DELETE | Transform::DIGIT | Transform::EMOJI,
        ] {
            let (flat, positions) = buffer.compact_offsets(pipeline, text).unwrap();
            assert_eq!(flat, pipeline.apply(text));
            let expected = text
                .bytes()
                .enumerate()
                .filter(|(_, b)| b.is_ascii_alphanumeric())
                .map(|(i, _)| i);
            assert!(expected.eq(positions.iter().copied().map(usize::from)));
            buffer.recycle_offsets(flat, positions);
            assert!(buffer.offsets.capacity() * size_of::<u16>() <= CACHE_BYTES);
        }
    }
    for text in ["a-ß", &"A!".repeat(32769)] {
        assert!(buffer.compact_offsets(ASCII_STAGES, text).is_none());
    }
}

#[test]
fn deletion_coverage_checks_removed_scalars_and_later_edits() {
    use crate::views::{ASCII_STAGES, delete_covers, deleted_marks, may_change};
    let marks = deleted_marks("xy-z");
    assert_eq!(deleted_marks("xyz"), 0);
    assert!(!delete_covers("x-y", Transform::NORMALIZE, marks));
    assert!(delete_covers("x-y", Transform::NORMALIZE, 0));
    assert!(!delete_covers("x™y", Transform::NORMALIZE, 0));
    let ascii: String = (0..=127).map(char::from).collect();
    assert!(delete_covers(
        &ascii,
        Transform::NORMALIZE | Transform::VARIANT,
        0
    ));
    assert!(!delete_covers(&ascii, Transform::NORMALIZE, marks));
    assert!(!delete_covers(
        &format!("{ascii}™"),
        Transform::NORMALIZE,
        0
    ));
    let check = (Transform::VARIANT | ASCII_STAGES).non_ascii_changes();
    assert!(may_change("⾒", check));
    assert!(may_change("見", check));
    assert!(!may_change("A-Ａ", check));
    assert!(!ASCII_STAGES.compact_normalized("A--B"));
    assert!(ASCII_STAGES.compact_normalized("Ａ--B"));
    let pair = ASCII_STAGES | Transform::VARIANT;
    assert!(pair.compact_normalized("Ａ--B"));
    assert!(pair.compact_normalized("⾒"));
    assert!(pair.compact_normalized("見"));
    assert!(!(Transform::VARIANT | Transform::DELETE).compact_normalized("Ａ--B"));
    let mut covers = true;
    let mut buffer = TextBuffer::default();
    assert_eq!(
        ASCII_STAGES.compact_text("Ａ™B", &mut buffer, &mut covers),
        "ab"
    );
    assert!(!covers);
}

#[test]
fn fused_edits_preserve_every_mapped_scalar_and_source_range() {
    let stages = crate::views::ASCII_STAGES
        | Transform::VARIANT
        | Transform::DIACRITIC
        | Transform::CONFUSABLE;
    let text: String = (0..=0x10ffff)
        .filter_map(char::from_u32)
        .filter(|&ch| stages.stages().any(|stage| stage.replacement(ch).is_some()))
        .collect();
    let mut buffer = ProjectionBuffer::default();
    for flags in (0..=stages.bits())
        .map(Transform)
        .filter(|flags| flags.fused())
    {
        // Build a reference by composing the stages independently. Adjacent
        // expansions and partial replacement hits must retain scalar endpoints.
        let staged = Projected::new(&text).then(flags, &mut buffer).unwrap();
        let view = flags.projected_with(&text, &mut buffer);
        assert_eq!(view.text, staged.text, "{flags}");
        assert_eq!(flags.apply(&text), staged.text, "{flags}");
        for (start, ch) in view.text.char_indices() {
            let range = start..start + ch.len_utf8();
            assert_eq!(
                view.original(range.clone()),
                staged.original(range),
                "{flags} at {start}"
            );
        }
    }
}

#[test]
fn ascii_case_edits_in_utf8_preserve_offsets_until_a_unicode_edit() {
    let mut buffer = ProjectionBuffer::default();
    for len in [127, 128, 129, 191, 192, 193, 4096] {
        let prefix = format!("界A{}", "x".repeat(len));
        for tail in ["", "ß", "Ａ", "ﬃ", "e\u{301}", "🙂", "É"] {
            let text = format!("{prefix}{tail}END");
            let mut expected = String::new();
            let mut origins = Vec::new();
            for (start, ch) in text.char_indices() {
                let old = expected.len();
                if let Some(replacement) = NORMALIZE.replacement(ch) {
                    expected.push_str(replacement);
                } else {
                    expected.push(ch);
                }
                for (offset, scalar) in expected[old..].char_indices() {
                    let idx = old + offset;
                    origins.push((idx..idx + scalar.len_utf8(), start..start + ch.len_utf8()));
                }
            }
            let view = Transform::NORMALIZE.projected_with(&text, &mut buffer);
            assert_eq!(view.text, expected);
            assert_eq!(Transform::NORMALIZE.apply(&text), expected);
            for (range, original) in origins {
                assert_eq!(view.original(range), original);
            }
            view.recycle(&mut buffer);
        }
    }
}

#[test]
fn folded_projection_resumes_at_the_first_non_ascii_key() {
    let mut buffer = ProjectionBuffer::default();
    let mut ids = TextBuffer::default();
    for pad in [
        0, 1, 6, 7, 8, 14, 15, 30, 31, 60, 61, 62, 63, 64, 125, 126, 127, 128, 255, 4095,
    ] {
        for suffix in ["", "🙂", "ß", "ßAＳ", "ﬃÉ", "Ａxyß", "𝕒B", "é中ßAC", "KFＡ"]
        {
            let text = format!("{}{}AbC🙂", "Q".repeat(pad), suffix);
            let expected = Transform::NORMALIZE.projected(&text);
            let actual = Projected::folded(&text, &mut buffer);
            if let Some((prefix, suffix)) = super::super::folded_parts(&text) {
                let flat = ids.folded(prefix, suffix);
                assert_eq!(flat, expected.text);
                ids.recycle(Cow::Owned(flat));
            } else {
                assert_eq!(text.to_ascii_lowercase(), expected.text);
            }
            assert_eq!(actual.text.to_ascii_lowercase(), expected.text);
            if matches!(actual.text, Cow::Owned(_)) {
                assert_eq!(actual.text, expected.text);
            }
            for (start, ch) in expected.text.char_indices() {
                let range = start..start + ch.len_utf8();
                assert_eq!(actual.original(range.clone()), expected.original(range));
            }
            actual.recycle(&mut buffer);
        }
    }
}

#[test]
fn folded_projections_preserve_source_ranges_between_sparse_and_dense_keys() {
    let mut buffer = ProjectionBuffer::default();
    let mut ids = TextBuffer::default();
    for pad in [
        0, 1, 7, 8, 31, 60, 61, 62, 63, 64, 65, 125, 126, 127, 128, 129, 255, 4096,
    ] {
        let gap = "Q".repeat(pad);
        for text in [
            format!("Zß{gap}ﬃB{gap}🙂éKC{gap}Ａ𝕒"),
            format!("AÉ{gap}🙂B{gap}ßCat{gap}ΣEND"),
            format!("{}X{gap}ﬃZ", "ßＡ𝕒KA🙂".repeat(24)),
        ] {
            let expected = Transform::NORMALIZE.projected(&text);
            let actual = Projected::folded(&text, &mut buffer);
            let (prefix, suffix) = super::super::folded_parts(&text).unwrap();
            let flat = ids.folded(prefix, suffix);
            assert_eq!(flat, expected.text);
            assert_eq!(actual.text, expected.text);
            assert_eq!(actual.original(0..actual.text.len()), 0..text.len());
            for (start, ch) in expected.text.char_indices() {
                let range = start..start + ch.len_utf8();
                assert_eq!(actual.original(range.clone()), expected.original(range));
            }
            ids.recycle(Cow::Owned(flat));
            actual.recycle(&mut buffer);
        }
    }

    // ASCII case changes after a multi-scalar expansion retain one
    // continuous byte displacement regardless of their number.
    let text = format!("ß{}", "A ".repeat(512));
    let view = Projected::folded(&text, &mut buffer);
    assert_eq!(view.spans.len(), 2);
    assert_eq!(view.original(0..1), 0..2);
    assert_eq!(view.original(1..2), 0..2);
    assert_eq!(view.original(2..3), 2..3);
}

#[test]
fn aligned_projection_covers_normalization_keys_and_scalars_across_blocks() {
    let mut buffer = ProjectionBuffer::default();
    if Projected::aligned("A", None, &mut buffer).is_none() {
        return;
    }
    // The normalization table is generated. Exercise all scalar values,
    // including every supplementary lead and possible continuation byte.
    let mut unchanged = String::new();
    let check = |s: &str, buffer: &mut ProjectionBuffer| {
        let view = Projected::aligned(s, None, buffer).unwrap();
        assert!(matches!(view.text, Cow::Borrowed(_)));
        assert_eq!(view.text, s);
    };
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let Some(value) = NORMALIZE.replacement(ch) else {
            unchanged.push(ch);
            if unchanged.len() >= 4096 {
                check(&unchanged, &mut buffer);
                unchanged.clear();
            }
            continue;
        };
        for pad in [0, 62, 63, 64, 127, 128] {
            let text = format!("{}{ch}", "A".repeat(pad));
            let direct = Projected::aligned(&text, None, &mut buffer);
            assert_eq!(
                direct.is_some(),
                value.len() == ch.len_utf8() && value.chars().count() == 1
            );
            if let Some(view) = direct {
                assert!(view.has_identity_offsets());
                assert_eq!(view.text, format!("{}{value}", "a".repeat(pad)));
                view.recycle(&mut buffer);
            } else {
                assert!(!ch.is_ascii());
            }
        }
    }
    check(&unchanged, &mut buffer);
    // The continuation of a two-byte mapping can be in the next block.
    // An exceptional edit must still be recognized after a partial fold.
    for pad in 0..128 {
        for (input, expected) in [
            ("ЖΑАЯÜ", "жαаяü"),
            ("ЁЖZ𐐀ЯႠА", "ёжz𐐨яⴀа"),
            ("Ж🚲А", "ж🚲а"),
            ("Я🌎深圳Z", "я🌎深圳z"),
        ] {
            let prefix = "x".repeat(pad);
            let text = format!("{prefix}{input}");
            let view = Projected::aligned(&text, None, &mut buffer).unwrap();
            assert_eq!(view.text, format!("{prefix}{expected}"));
            view.recycle(&mut buffer);
            for extra in ["㍿", "K", "𝛂"] {
                let text = format!("{text}{extra}");
                assert!(Projected::aligned(&text, None, &mut buffer).is_none());
            }
        }
    }
}
