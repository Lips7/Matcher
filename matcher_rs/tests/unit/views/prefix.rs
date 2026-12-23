use super::*;

#[test]
fn every_pipeline_pair_shares_only_its_ordered_prefix() {
    let pipeline = Transform;
    for a in (0..=63).map(pipeline) {
        for b in (0..=63).map(pipeline) {
            let shared = SharedPrefixes::new([a, b].into_iter());
            for text in ["Ａ中", "臺灣～ ﬃ👩‍💻", "a-b", "㑯"] {
                let mut views = SharedViews::new(text, shared);
                let mut buffer = TextBuffer::default();
                for p in [a, b, a] {
                    assert_eq!(views.apply(p, &mut buffer), p.apply(text), "{a:?} {b:?}");
                }
            }
        }
    }
}

#[test]
fn shared_common_prefixes_respect_order_and_active_suffix() {
    use Transform as P;
    let v = P::VARIANT;
    let d = P::DELETE;
    let n = P::NORMALIZE;
    let r = P::ROMANIZE;
    let c = P::ROMANIZE_COMPACT;
    let e = P::EMOJI;
    let pipelines = [
        v | n | r,
        v | n | c,
        v | d | n | e,
        d | n | r,
        d | n | c,
        n | r,
        n | c,
    ];
    let shared = SharedPrefixes::new(pipelines.into_iter());
    // Normalize precedes Variant, so no pipeline starts with Variant.
    assert_eq!(shared.common[v.bits().trailing_zeros() as usize], P::NONE);
    assert_eq!(shared.common[d.bits().trailing_zeros() as usize], d | n);
    assert_eq!(shared.common[n.bits().trailing_zeros() as usize], n);
    for text in ["臺灣Ａ ﬃ~😀", "Ａ", "a~b", "中文", "unchanged", "😀㑯Ａ"] {
        let mut views = SharedViews::new(text, shared);
        let mut buffer = TextBuffer::default();
        for p in pipelines.into_iter().chain(pipelines.into_iter().rev()) {
            assert_eq!(views.apply(p, &mut buffer), p.apply(text), "{p:?} {text}");
        }
    }
}

#[test]
fn shared_two_stage_prefix_keeps_downstream_edits() {
    use Transform as P;
    let head = P::VARIANT | P::NORMALIZE;
    let pipelines = [
        head | P::ROMANIZE,
        head | P::ROMANIZE_COMPACT,
        head | P::DIGIT,
    ];
    let shared = SharedPrefixes::new(pipelines.into_iter());
    assert_eq!(
        shared.common[P::NORMALIZE.bits().trailing_zeros() as usize],
        head
    );
    for text in ["臺灣Ａ😀", "臺灣", "Ａ", "😀", "unchanged"] {
        let mut views = SharedViews::new(text, shared);
        let mut buffer = TextBuffer::default();
        for p in pipelines.into_iter().chain(pipelines.into_iter().rev()) {
            assert_eq!(views.apply(p, &mut buffer), p.apply(text), "{p:?} {text}");
        }
    }
    // A changed leading stage must not discard later transformations.
    let text = "臺灣";
    let variant = P::VARIANT.apply(text);
    assert_ne!(variant, text);
    assert_ne!(P::ROMANIZE.apply(&variant), variant);
}

#[test]
fn active_suffix_cannot_use_another_buckets_deeper_prefix() {
    use Transform as P;
    let n = P::NORMALIZE;
    let r = P::ROMANIZE;
    let c = P::ROMANIZE_COMPACT;
    let pipelines = [P::DELETE | n | c, n | r, n | r | P::CONFUSABLE];
    let shared = SharedPrefixes::new(pipelines.into_iter());
    assert_eq!(shared.common[n.bits().trailing_zeros() as usize], n | r);
    let mut views = SharedViews::new("Ａ中", shared);
    let mut buffer = TextBuffer::default();
    assert_eq!(
        views.apply(pipelines[1], &mut buffer),
        (n | r).apply("Ａ中")
    );
    assert_eq!(
        views.apply(pipelines[0], &mut buffer),
        (n | c).apply("Ａ中")
    );
}

#[test]
fn active_suffix_skips_only_unaffected_leading_stages() {
    let pipeline =
        Transform::VARIANT | Transform::DELETE | Transform::NORMALIZE | Transform::ROMANIZE;
    assert_eq!(
        pipeline.active_suffix(Transform::NORMALIZE.bits()),
        Transform::NORMALIZE | Transform::VARIANT | Transform::ROMANIZE
    );
    assert_eq!(pipeline.active_suffix(0), Transform::NONE);
    assert_eq!(Transform::NONE.active_suffix(u16::MAX), Transform::NONE);
}

#[test]
fn source_mask_stops_after_64_bytes() {
    let shared = SharedPrefixes::new([Transform::DELETE, Transform::DELETE].into_iter());
    assert!(shared.source_mask(&"a".repeat(64)).is_some());
    assert!(shared.source_mask(&"a".repeat(65)).is_none());
    assert!(SharedPrefixes::default().source_mask("a").is_none());
}

#[test]
fn explicit_digits_prevent_sharing_an_ordinary_fold() {
    for first in [Transform::NORMALIZE, Transform::VARIANT] {
        let shared = SharedPrefixes::new([first, first | Transform::DIGIT].into_iter());
        assert!(shared.is_empty());
    }
}

#[test]
fn shared_projections_preserve_source_ranges() {
    let text = "㑮臺灣~Ａﬃ中文😀天气! music ".repeat(8);
    for (first, tail) in [
        (Transform::VARIANT, Transform::ROMANIZE),
        (
            Transform::DELETE,
            Transform::NORMALIZE | Transform::ROMANIZE,
        ),
        (Transform::NORMALIZE, Transform::ROMANIZE_COMPACT),
        (Transform::ROMANIZE, Transform::CONFUSABLE),
    ] {
        let pipelines = [first, first | tail];
        let shared = SharedPrefixes::new(pipelines.into_iter());
        assert!(shared.projection_stage(&"x".repeat(127)).is_none());
        let stage = shared.projection_stage(&text).unwrap();
        let base = stage.projected(&text);
        assert_eq!(stage, first);
        for pipeline in pipelines {
            let continued = base.then(pipeline.without(stage), &mut Default::default());
            let actual = continued.as_ref().unwrap_or(&base);
            let expected = pipeline.projected(&text);
            assert_eq!(actual.text, expected.text, "{pipeline:?}");
            for start in 0..actual.text.len() {
                for end in start + 1..=(start + 4).min(actual.text.len()) {
                    assert_eq!(
                        actual.original(start..end),
                        expected.original(start..end),
                        "{pipeline:?} {start}..{end}"
                    );
                }
            }
        }
    }
}

#[test]
fn shared_views_match_direct_pipelines() {
    let pipelines: Vec<_> = (1..=Transform::MASK)
        .filter_map(|bits| Transform::checked(bits).ok())
        .collect();
    let prefixes = SharedPrefixes::new(pipelines.iter().copied());
    let texts = [
        "中文繁體臺灣".to_owned(),
        "⑴參叄㆒⼀ſĲ".repeat(3),
        "西\u{fe0f}安🔥中\u{200d}国".to_owned(),
        "車西\u{301}安🪅\u{301}🔥".to_owned(),
        "Hello Ａ臺灣 㑯!".to_owned(),
        "unchanged".to_owned(),
        "😀㑯Ａ".to_owned(),
        "а一Ée\u{301}™🔥㊗".to_owned(),
        "㑯".to_owned(),
        format!("{}臺", "x".repeat(60)),
        format!("{}臺", "x".repeat(61)),
        format!("{}臺", "x".repeat(62)),
    ];
    for text in texts {
        let mut shared = SharedViews::new(&text, prefixes);
        for pipeline in pipelines
            .iter()
            .copied()
            .chain(pipelines.iter().rev().copied())
        {
            assert_eq!(
                shared.apply(pipeline, &mut TextBuffer::default()),
                pipeline.apply(&text),
                "{text:?} {pipeline:?}"
            );
        }
    }
}
