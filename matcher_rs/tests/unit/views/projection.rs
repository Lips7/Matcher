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
