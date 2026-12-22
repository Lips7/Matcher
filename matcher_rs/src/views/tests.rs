mod ascii_fold;
mod shared_prefix;

use std::borrow::Cow;

use super::{
    ascii::ascii_has_uppercase_swar as ascii_has_uppercase,
    mapping::{DELETE, EMOJI, NORMALIZE, ROMANIZE, ROMANIZE_CHAR, VARIANT, edits},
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
        &ROMANIZE_CHAR,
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
    let variant = Transform::VARIANT_NORM.projected("臺臺");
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
fn ordered_mask_preserves_every_stage() {
    for bits in 0..=Transform::all().bits() {
        let flags = Transform::from_bits_truncate(bits);
        assert_eq!(
            Transform::from_ordered(flags.ordered_bits()),
            flags - Transform::NONE
        );
    }
}

#[test]
fn names_and_normalization_preserve_iteration() {
    assert_eq!(Transform::default(), Transform::empty());
    assert!(Transform::checked(0).is_err());
    assert!(Transform::checked(1024).is_err());
    assert_eq!(
        Transform::from_name("DELETE_NORMALIZE"),
        Some(Transform::DELETE_NORMALIZE)
    );
    assert_eq!(
        Transform::from_name("VARIANT_NORM_DELETE_NORMALIZE"),
        Some(Transform::VARIANT_NORM_DELETE_NORMALIZE)
    );
    assert_eq!(
        (Transform::ROMANIZE | Transform::DIACRITIC).to_string(),
        "romanize_diacritic"
    );
    assert_eq!(Transform::DELETE_NORMALIZE.to_string(), "delete_normalize");
    assert_eq!(
        format!("{:?}", Transform::VARIANT_NORM),
        "Transform(VARIANT_NORM)"
    );
    let composite = Transform::NONE | Transform::VARIANT_NORM | Transform::DELETE;
    assert_eq!(
        Transform::checked(composite.bits()).unwrap(),
        Transform::VARIANT_NORM | Transform::DELETE
    );
    assert_eq!(
        composite.iter().collect::<Vec<_>>(),
        vec![Transform::NONE, Transform::VARIANT_NORM, Transform::DELETE]
    );
    assert_eq!(
        Transform::DELETE_NORMALIZE,
        Transform::DELETE | Transform::NORMALIZE
    );
    assert_eq!(Transform::checked(1).unwrap(), Transform::NONE);
    assert_eq!(
        Transform::checked((Transform::ROMANIZE | Transform::ROMANIZE_CHAR).bits()).unwrap(),
        Transform::ROMANIZE
    );
    assert_eq!(Transform::empty().to_string(), "");
    assert_eq!(composite.to_string(), "none_variant_norm_delete");
}

#[cfg(feature = "serde")]
#[test]
fn transform_serde_uses_validated_bits() {
    let flags = Transform::VARIANT_NORM | Transform::DELETE;
    assert_eq!(serde_json::to_string(&flags).unwrap(), "6");
    assert_eq!(serde_json::from_str::<Transform>("6").unwrap(), flags);
    assert_eq!(
        serde_json::from_str::<Transform>("896").unwrap(),
        Transform::DIACRITIC | Transform::CONFUSABLE | Transform::NUMBER
    );
    assert!(serde_json::from_str::<Transform>("1024").is_err());
}

#[test]
fn transformation_preserves_borrowing_and_stage_order() {
    assert!(matches!(
        Transform::VARIANT_NORM.apply("plain"),
        Cow::Borrowed("plain")
    ));
    let pipeline = Transform::VARIANT_NORM | Transform::DELETE | Transform::NORMALIZE;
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
            let pipeline = Transform::from_bits(bits << 1).unwrap();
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
        Transform::NORMALIZE | Transform::DIACRITIC | Transform::CONFUSABLE | Transform::NUMBER;
    let mut text = String::from("中文");
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        if folds.stages().any(|stage| stage.replacement(ch).is_some()) {
            text.push(ch);
        }
    }
    for removed in folds.iter().chain([Transform::empty()]) {
        let flags = folds - removed;
        assert_eq!(flags.apply(&text), flags.projected(&text).text);
    }
}

#[test]
fn reverse_source_ranges_match_projection() {
    for input in ["aＡﬃß國中🔥\u{fe0f}𐀀zé\u{301}а一", "!a-b!c!", "!!中!文!"] {
        for stage in [
            Transform::VARIANT_NORM,
            Transform::DELETE,
            Transform::NORMALIZE,
            Transform::ROMANIZE,
            Transform::ROMANIZE_CHAR,
            Transform::EMOJI_NORM,
            Transform::DIACRITIC,
            Transform::CONFUSABLE,
            Transform::NUMBER,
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
        (Transform::VARIANT_NORM, &VARIANT),
        (Transform::DELETE, &DELETE),
        (Transform::NORMALIZE, &NORMALIZE),
        (Transform::DIACRITIC, &mapping::DIACRITIC),
        (Transform::CONFUSABLE, &mapping::CONFUSABLE),
        (Transform::NUMBER, &mapping::NUMBER),
        (Transform::ROMANIZE, &ROMANIZE),
        (Transform::ROMANIZE_CHAR, &ROMANIZE_CHAR),
        (Transform::EMOJI_NORM, &EMOJI),
    ];
    for bits in 0..=2047 {
        let transform = Transform::from_bits_retain(bits);
        let expected: Vec<_> = ordered
            .iter()
            .filter(|(flag, _)| transform.contains(*flag))
            .map(|(flag, stage)| match *flag {
                Transform::DELETE if transform.contains(Transform::EMOJI_NORM) => {
                    &mapping::DELETE_KEEP_EMOJI
                }
                Transform::NORMALIZE if transform.contains(Transform::EMOJI_NORM) => {
                    &mapping::NORMALIZE_KEEP_EMOJI
                }
                _ => *stage,
            })
            .collect();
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
