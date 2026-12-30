#[path = "views/ascii_fold.rs"]
mod ascii_fold;
#[path = "views/shared_prefix.rs"]
mod shared_prefix;

use std::borrow::Cow;

use super::{
    ascii::ascii_has_uppercase_swar as ascii_has_uppercase,
    mapping::{DELETE, EMOJI, NORMALIZE, ROMANIZE, ROMANIZE_COMPACT, VARIANT, edits},
    *,
};

#[test]
fn ascii_uppercase_state_matches_scalar_at_all_offsets() {
    for len in (0..=160).chain([255, 256, 257, 319, 320, 511]) {
        let plain = "a".repeat(len);
        assert_eq!(ascii::ascii_uppercase(&plain), Some(false));
        for offset in 0..len {
            let mut bytes = plain.as_bytes().to_vec();
            bytes[offset] = b'Z';
            let uppercase = std::str::from_utf8(&bytes).unwrap();
            assert_eq!(ascii::ascii_uppercase(uppercase), Some(true));
            let mixed = format!("{}é{}", &uppercase[..offset], &uppercase[offset..]);
            assert_eq!(ascii::ascii_uppercase(&mixed), None);
            let late = format!("{uppercase}é");
            assert_eq!(ascii::ascii_uppercase(&late), None);
        }
    }
    for prefix in 0..16 {
        let storage = format!(
            "{}{}Z{}é",
            "x".repeat(prefix),
            "a".repeat(80),
            "a".repeat(48)
        );
        assert_eq!(ascii::ascii_uppercase(&storage[prefix..]), None);
        assert_eq!(
            ascii::ascii_uppercase(&storage[prefix..storage.len() - 2]),
            Some(true)
        );
    }
}

#[test]
fn uppercase_detection_matches_scalar_for_each_lane_and_tail() {
    for len in 0..=24 {
        for lane in 0..len {
            for byte in 0..=127 {
                let mut bytes = vec![b'a'; len];
                bytes[lane] = byte;
                let text = std::str::from_utf8(&bytes).unwrap();
                assert_eq!(ascii_has_uppercase(text), byte.is_ascii_uppercase());
            }
        }
    }
    for first in 0..=127 {
        for second in 0..=127 {
            let bytes = [first, second, first, second, first, second, first, second];
            let text = std::str::from_utf8(&bytes).unwrap();
            assert_eq!(
                ascii_has_uppercase(text),
                bytes.iter().any(u8::is_ascii_uppercase)
            );
        }
    }
}

#[test]
fn edits_match_scalar_lookup_for_ascii_and_mixed_text() {
    let ascii: String = (0..=127).map(char::from).collect();
    let mixed = format!("{ascii}測Ａ🙂é\u{10ffff}{ascii}简中文");
    for stage in [
        &VARIANT,
        &DELETE,
        &NORMALIZE,
        &ROMANIZE,
        &ROMANIZE_COMPACT,
        &EMOJI,
    ] {
        assert_eq!(
            stage.ascii_keys,
            ascii.chars().any(|ch| stage.replacement(ch).is_some())
        );
        for text in ["", "plain ascii 123", ascii.as_str(), mixed.as_str()] {
            let expected: Vec<_> = text
                .char_indices()
                .filter_map(|(start, ch)| {
                    stage
                        .replacement(ch)
                        .map(|value| (start, start + ch.len_utf8(), value))
                })
                .collect();
            assert_eq!(edits(text, stage).collect::<Vec<_>>(), expected);
        }
    }
}

#[test]
fn identity_projection_survives_ascii_edits_before_width_changes() {
    let initial = Projected::new("A~ＢxＣ");
    let normalized = initial.transform(&NORMALIZE).unwrap();
    assert_eq!(normalized.text, "a~bxc");
    for (view, source) in [
        (0..1, 0..1),
        (1..2, 1..2),
        (2..3, 2..5),
        (3..4, 5..6),
        (4..5, 6..9),
    ] {
        assert_eq!(normalized.original(view), source);
    }
    let deleted = normalized.transform(&DELETE).unwrap();
    assert_eq!(deleted.text, "abxc");
    for (view, source) in [(0..1, 0..1), (1..2, 2..5), (2..3, 5..6), (3..4, 6..9)] {
        assert_eq!(deleted.original(view), source);
    }
    let ascii = Transform::NORMALIZE.projected("ABx");
    assert!(ascii.has_identity_offsets());
    assert_eq!(ascii.original(1..3), 1..3);

    let expanded = (Transform::NORMALIZE | Transform::CONFUSABLE).projected("AÆ~B");
    assert_eq!(expanded.text, "aae~b");
    assert_eq!(expanded.original(0..1), 0..1);
    assert_eq!(expanded.original(1..2), 1..3);
    assert_eq!(expanded.original(2..3), 1..3);
    let deleted = expanded.transform(&DELETE).unwrap();
    assert_eq!(deleted.text, "aaeb");
    assert_eq!(deleted.original(1..3), 1..3);
    assert_eq!(deleted.original(3..4), 4..5);
}

#[test]
fn identity_projection_preserves_equal_width_scalars_but_not_expansions() {
    let variant = Transform::VARIANT.projected("臺臺");
    assert_eq!(variant.text, "台台");
    assert!(variant.has_identity_offsets());
    assert_eq!(variant.original(3..6), 3..6);

    let normalized = variant.transform(&NORMALIZE).unwrap_or(variant);
    let deleted = normalized.transform(&DELETE).unwrap_or(normalized);
    assert_eq!(deleted.original(0..3), 0..3);
    assert_eq!(deleted.original(3..6), 3..6);

    let sigma = Transform::NORMALIZE.projected("ΣΣ");
    assert_eq!(sigma.text, "σσ");
    assert!(sigma.has_identity_offsets());
    assert!(sigma.transform(&NORMALIZE).is_none());
    let twice = sigma.transform(&mapping::CONFUSABLE).unwrap();
    assert_eq!(twice.text, "oo");
    assert_eq!(twice.original(0..1), 0..2);
    assert_eq!(twice.original(1..2), 2..4);

    let expanded = Transform::NORMALIZE.projected("ﬃ");
    assert_eq!(expanded.text, "ffi");
    assert!(!expanded.has_identity_offsets());
    for index in 0..3 {
        assert_eq!(expanded.original(index..index + 1), 0..3);
    }
}

#[test]
fn flags_match_stage_order() {
    for stage in pipeline::STAGES {
        assert!(std::ptr::eq(
            stage.flag.stages().next().unwrap(),
            stage.mapping
        ));
    }
    assert!(Transform::DELETE.contains(Transform::NONE));
    assert_eq!(Transform::DELETE.to_string(), "delete");
    assert_eq!(Transform::default(), Transform::NONE);
    assert_eq!(Transform::checked(0).unwrap(), Transform::NONE);
    assert_eq!(Transform::NONE.to_string(), "none");
    assert_eq!(
        (Transform::ROMANIZE | Transform::DIACRITIC).to_string(),
        "romanize_diacritic"
    );
    assert!(Transform::checked(512).is_err());
    assert!(Transform::checked(192).is_err());
}

#[test]
fn transformation_preserves_borrowing_and_stage_order() {
    assert!(matches!(
        Transform::VARIANT.apply("plain"),
        Cow::Borrowed("plain")
    ));
    let pipeline = Transform::VARIANT | Transform::DELETE | Transform::NORMALIZE;
    assert_eq!(pipeline.apply("~測~Ａ~"), "测a");
}

#[test]
fn projected_and_plain_views_agree_for_every_pipeline() {
    for text in [
        "國體 ＡＢＣ 中😀 ~ ".repeat(256),
        "ＣＡＦÉ а一二三 ß 𝕬 𐀀 e\u{301} ⑴ Ⅸ".to_owned(),
        format!(
            "{}國體 ＡＢＣ 中😀{}",
            "plain text ".repeat(128),
            " plain text".repeat(128)
        ),
        "ABC-123! text_45 / TEST@domain.com #[]() ~ ".repeat(256),
    ] {
        for bits in 0..512 {
            let Ok(pipeline) = Transform::checked(bits) else {
                continue;
            };
            assert_eq!(
                pipeline.projected(&text).text,
                pipeline.apply(&text),
                "{pipeline}"
            );
        }
    }
}

#[test]
fn fused_folds_match_staged_projection_for_every_mapped_scalar() {
    let folds =
        Transform::NORMALIZE | Transform::DIACRITIC | Transform::CONFUSABLE | Transform::DIGIT;
    let mut text = String::from("中文");
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        if folds.stages().any(|stage| stage.replacement(ch).is_some()) {
            text.push(ch);
        }
    }
    for removed in Transform::FLAGS
        .iter()
        .map(|&(_, t)| t)
        .filter(|&t| folds.contains(t))
    {
        let flags = folds.without(removed);
        assert_eq!(flags.apply(&text), flags.projected(&text).text);
    }
}

#[test]
fn reverse_source_ranges_match_projection() {
    for input in ["aＡﬃß國中🔥\u{fe0f}𐀀zé\u{301}а一", "!a-b!c!", "!!中!文!"] {
        for stage in [
            Transform::VARIANT,
            Transform::DELETE,
            Transform::NORMALIZE,
            Transform::ROMANIZE_COMPACT,
            Transform::DIACRITIC,
            Transform::CONFUSABLE,
            Transform::DIGIT,
        ] {
            let view = stage.projected(input);
            let boundaries: Vec<_> = view
                .text
                .char_indices()
                .map(|(offset, _)| offset)
                .chain(std::iter::once(view.text.len()))
                .collect();
            let mut resolve = stage.source_ranges(input);
            for (i, &end) in boundaries.iter().enumerate() {
                for &start in &boundaries[..i] {
                    assert_eq!(
                        resolve(start..end),
                        view.original(start..end),
                        "{stage:?} {start}..{end}"
                    );
                    assert_eq!(
                        stage.source_range_from_end(input, view.text.len() - end, end - start),
                        view.original(start..end),
                        "{stage:?} {start}..{end}"
                    );
                }
            }
        }
    }
}

#[test]
fn stages_preserve_order_for_all_retained_bits() {
    let ordered = [
        (Transform::DELETE, &DELETE),
        (Transform::NORMALIZE, &NORMALIZE),
        (Transform::VARIANT, &VARIANT),
        (Transform::DIGIT, &mapping::DIGIT),
        (Transform::ROMANIZE, &ROMANIZE),
        (Transform::ROMANIZE_COMPACT, &ROMANIZE_COMPACT),
        (Transform::EMOJI, &EMOJI),
        (Transform::DIACRITIC, &mapping::DIACRITIC),
        (Transform::CONFUSABLE, &mapping::CONFUSABLE),
    ];
    for bits in 0..=Transform::MASK {
        let transform = Transform(bits);
        let mut expected: Vec<_> = ordered
            .iter()
            .filter(|(flag, _)| transform.contains(*flag))
            .map(|(flag, stage)| match *flag {
                Transform::ROMANIZE if transform.contains(Transform::EMOJI) => {
                    &mapping::ROMANIZE_WITH_EMOJI
                }
                Transform::DELETE if transform.contains(Transform::EMOJI) => {
                    &mapping::DELETE_KEEP_EMOJI
                }
                Transform::NORMALIZE if transform.contains(Transform::EMOJI) => {
                    &mapping::NORMALIZE_KEEP_EMOJI
                }
                _ => *stage,
            })
            .collect();
        if transform.contains(Transform::DIACRITIC)
            && let Some(index) = expected.iter().position(|stage| stage.spaced())
        {
            expected.insert(index, &mapping::COMBINING_MARKS);
        }
        if transform.contains(Transform::DIGIT)
            && let Some(index) = expected
                .iter()
                .position(|stage| matches!(stage.flag, Transform::NORMALIZE | Transform::VARIANT))
        {
            expected.insert(index, &mapping::DIGIT);
        }
        let actual: Vec<_> = transform.stages().collect();
        assert_eq!(actual.len(), expected.len(), "{bits:#010b}");
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(a, b)| std::ptr::eq(*a, b)),
            "{bits:#010b}"
        );
    }
}

#[test]
fn compatibility_and_variant_maps_reach_a_common_form() {
    let flags = Transform::NORMALIZE | Transform::VARIANT;
    for table in [
        include_str!("../../process_map/NORMALIZE.txt"),
        include_str!("../../process_map/VARIANT.txt"),
    ] {
        for row in table.lines() {
            let (key, _) = row.split_once('\t').unwrap();
            let once = flags.apply(key);
            assert_eq!(flags.apply(&once), once, "{key:?}");
        }
    }
}

#[test]
fn flag_numbers_are_stable_independently_of_order() {
    for (bit, flag) in [
        Transform::VARIANT,
        Transform::DELETE,
        Transform::NORMALIZE,
        Transform::DIACRITIC,
        Transform::CONFUSABLE,
        Transform::DIGIT,
        Transform::ROMANIZE,
        Transform::ROMANIZE_COMPACT,
        Transform::EMOJI,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(flag.bits(), 1 << bit);
    }
    assert_eq!(Transform::FLAGS.len(), pipeline::STAGES.len() + 1);
}

#[test]
fn explicit_digits_survive_compatibility_and_variant_folds() {
    for flags in [
        Transform::NORMALIZE,
        Transform::VARIANT,
        Transform::NORMALIZE | Transform::VARIANT,
    ] {
        let pipeline = flags | Transform::DIGIT;
        for row in include_str!("../../process_map/DIGIT.txt").lines() {
            let (key, digit) = row.split_once('\t').unwrap();
            assert_eq!(pipeline.apply(key), digit, "{key:?} {pipeline}");
            assert_eq!(pipeline.projected(key).text, digit, "{key:?} {pipeline}");
        }
    }
}

#[test]
fn confusable_folds_the_normalized_scalar_without_merging_ascii_letters() {
    let flags = Transform::NORMALIZE | Transform::CONFUSABLE;
    for row in include_str!("../../process_map/CONFUSABLE.txt").lines() {
        let (key, target) = row.split_once('\t').unwrap();
        assert_eq!(Transform::CONFUSABLE.apply(key), target);
        let normalized = Transform::NORMALIZE.apply(key);
        assert_eq!(
            flags.apply(key),
            Transform::CONFUSABLE.apply(&normalized),
            "{key:?}"
        );
    }
    assert_eq!(flags.apply("ſĲ"), "sij");
    assert_ne!(flags.apply("s"), flags.apply("f"));
}

#[test]
fn normalization_key_mask_and_order_match_scalar_replacements() {
    let mut keys = normalization_keys();
    for ch in ('\0'..=char::MAX).filter(|&ch| is_normalization_key(ch)) {
        assert_eq!(keys.next(), normalized_scalar(ch).map(|out| (ch, out)));
    }
    assert_eq!(keys.next(), None);
}
