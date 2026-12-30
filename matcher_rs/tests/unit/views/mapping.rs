use super::*;
use crate::Transform;

fn lookup_safe(stage: &Mapping, code: usize) -> Option<&'static str> {
    let page = u16::from_le_bytes(stage.top[code >> 8]) as usize;
    let id = u16::from_le_bytes(stage.pages[(page << 8) | (code & 255)]) as usize;
    (id != 0).then(|| {
        let value = &stage.values[u32::from_le_bytes(stage.offsets[id - 1]) as usize
            ..u32::from_le_bytes(stage.offsets[id]) as usize];
        stage.output(value)
    })
}

fn transform(text: &str, stage: &'static Mapping) -> Option<String> {
    transform_with(text, stage, &mut TextBuffer::default())
}

fn scalar_transform(text: &str, stage: &Mapping) -> Option<String> {
    let mut changed = false;
    let mut output = String::new();
    let mut generated_space = false;
    for ch in text.chars() {
        if let Some(value) = stage.replacement(ch) {
            changed = true;
            if stage.spaced() && !value.is_empty() {
                output.push_str(if output.is_empty() || output.ends_with(' ') {
                    value.trim_start()
                } else {
                    value
                });
                generated_space = true;
            } else {
                output.push_str(value);
            }
        } else {
            if generated_space && ch == ' ' {
                output.pop();
            }
            generated_space = false;
            output.push(ch);
        }
    }
    if generated_space {
        output.pop();
    }
    changed.then_some(output)
}

#[test]
fn romanize_values_have_space_boundaries() {
    for offsets in ROMANIZE.offsets.windows(2) {
        let start = u32::from_le_bytes(offsets[0]) as usize;
        let end = u32::from_le_bytes(offsets[1]) as usize;
        let value = &ROMANIZE.values[start..end];
        assert!(value.starts_with(' ') && value.ends_with(' '), "{value:?}");
    }
}

#[test]
fn romanized_token_sets_match_only_mapped_words() {
    let empty = RomanizedTokens::build(&["zzzzqzx", "qzxzzzz"]).unwrap();
    assert_eq!(empty.hits("中国 zzzzqzx").next(), None);

    let mixed = RomanizedTokens::build(&["zhong", "zzzzqzx", "hong", "guo"]).unwrap();
    assert_eq!(
        mixed.hits("中国中").collect::<Vec<_>>(),
        [(0..3, 0b0101), (3..6, 0b1000)]
    );
    assert_eq!(mixed.hits("zhong guo").next(), None);
}

#[test]
fn single_romanized_token_finds_the_first_mapped_span() {
    for needle in ["zhong", "hong", "guo", "zzzzqzx"] {
        let single = RomanizedToken::build(needle).unwrap();
        let tokens = RomanizedTokens::build(&[needle]).unwrap();
        for padding in [0, 15, 16, 31, 32, 63, 64, 65, 256] {
            let text = format!("{}😀中国中{}", "x".repeat(padding), "y".repeat(padding));
            let expected = text.char_indices().find_map(|(offset, ch)| {
                ROMANIZE
                    .replacement(ch)
                    .is_some_and(|s| s.contains(needle))
                    .then(|| offset..offset + ch.len_utf8())
            });
            assert_eq!(single.find(&text), expected);
            assert_eq!(tokens.hits(&text).next().map(|(span, _)| span), expected);
        }
    }
}

#[test]
fn ascii_delete_matches_scalar_and_preserves_offsets() {
    use std::borrow::Cow;

    assert!(DELETE.values.is_empty());
    let ascii: String = (0..=127u8).map(char::from).collect();
    for text in ["", "abc123", "!\0", ascii.as_str(), "a!b\0c"] {
        let expected = scalar_transform(text, &DELETE);
        assert_eq!(transform(text, &DELETE), expected);
        let output = Transform::DELETE.apply(text);
        assert_eq!(output.as_ref(), expected.as_deref().unwrap_or(text));
        if expected.is_none() {
            assert!(matches!(output, Cow::Borrowed(_)));
        }
    }

    let text = "a!b\0c";
    let projected = super::super::projection::Projected::new(text)
        .transform(&DELETE)
        .unwrap();
    let origins: Vec<_> = text
        .char_indices()
        .filter(|&(_, ch)| DELETE.replacement(ch).is_none())
        .map(|(offset, _)| offset)
        .collect();
    assert_eq!(projected.text.len(), origins.len());
    for (offset, origin) in origins.into_iter().enumerate() {
        assert_eq!(projected.original(offset..offset + 1), origin..origin + 1);
    }
}

#[test]
fn ascii_compaction_matches_scalar_for_every_keep_mask_and_tail() {
    for len in [63, 64, 65, 127, 128, 129, 255, 256, 257, 319, 320, 321, 513] {
        for mask in 0u8..=255 {
            // First deletion starts the kernel at byte one. Every complete
            // block after it has exactly the requested alphanumeric mask.
            let mut text = String::from("!");
            for i in 0..len - 1 {
                let set = if mask & (1 << (i % 8)) != 0 {
                    b"azAZ09"
                } else {
                    b"@[/:`{"
                };
                text.push(set[i % set.len()] as char);
            }
            let keep = |b: u8| b.is_ascii_alphanumeric();
            let expected: String = text.bytes().filter(|&b| keep(b)).map(char::from).collect();
            for runs in [false, true] {
                let collect = |indices: &mut Vec<usize>, start, end| indices.extend(start..end);
                let take = || (String::new(), Vec::new());
                let (out, positions) = if runs {
                    super::super::ascii::compact::<true, _>(&text, keep, true, take, collect)
                } else {
                    super::super::ascii::compact::<false, _>(&text, keep, true, take, collect)
                }
                .unwrap();
                assert_eq!(out, expected, "len={len}, mask={mask}");
                if runs {
                    assert!(
                        positions.into_iter().eq(text
                            .bytes()
                            .enumerate()
                            .filter_map(|(i, b)| keep(b).then_some(i)))
                    );
                } else {
                    assert!(positions.is_empty());
                }
            }
        }
    }
}

#[test]
fn ascii_delete_reuses_buffer_at_boundaries() {
    let mut buffer = TextBuffer::default();
    for _ in 0..3 {
        for len in [0, 1, 63, 64, 65, 4095, 4096, 4097] {
            for text in [
                "a".repeat(len),
                "!".repeat(len),
                if len == 0 {
                    String::new()
                } else {
                    format!("!{}", "a".repeat(len - 1))
                },
                if len == 0 {
                    String::new()
                } else {
                    format!("{}!", "a".repeat(len - 1))
                },
            ] {
                let actual = transform_with(&text, &DELETE, &mut buffer);
                assert_eq!(actual, scalar_transform(&text, &DELETE));
                if let Some(output) = actual {
                    buffer.recycle(std::borrow::Cow::Owned(output));
                }
            }
        }
    }
}

#[test]
fn diacritic_only_strips_latin_letters_and_basic_combining_marks() {
    let text = "é e\u{0301} \u{1abf}\u{1dca}\u{1dd4}\u{036f} Ελληνικά";
    assert_eq!(
        Transform::DIACRITIC.apply(text),
        "e e \u{1abf}\u{1dca}\u{1dd4} Ελληνικά"
    );
}

#[test]
fn romanize_variants_share_values_with_distinct_spacing() {
    for (text, spaced, plain) in [
        ("中a文", "zhong a wen", "zhongawen"),
        ("かな", "ka na", "kana"),
        ("😀", "😀", "😀"),
    ] {
        assert_eq!(Transform::ROMANIZE.apply(text), spaced);
        assert_eq!(Transform::ROMANIZE_COMPACT.apply(text), plain);
    }
}

#[test]
fn non_ascii_delete_matches_scalar() {
    for text in ["a!中é\0b", "😀，臺灣", "中文", "\0é!"] {
        assert_eq!(transform(text, &DELETE), scalar_transform(text, &DELETE));
    }
}

#[test]
fn edits_match_scalar_reference_at_block_edges() {
    for stage in [
        &VARIANT,
        &DELETE,
        &NORMALIZE,
        &ROMANIZE,
        &ROMANIZE_COMPACT,
        &EMOJI,
    ] {
        for left in [0, 1, 63, 64, 65, 127, 128, 129] {
            for right in [0, 1, 63, 64, 65, 127, 128, 129] {
                for text in [
                    format!("{}臺中，🔥éＡß{}", "a".repeat(left), "Z".repeat(right)),
                    format!("{}A臺中，🔥éＡßB{}", "a".repeat(left), "z".repeat(right)),
                ] {
                    let expected: Vec<_> = text
                        .char_indices()
                        .filter_map(|(start, ch)| {
                            stage
                                .replacement(ch)
                                .map(|value| (start, start + ch.len_utf8(), value))
                        })
                        .collect();
                    assert_eq!(edits(&text, stage).collect::<Vec<_>>(), expected);
                    assert_eq!(transform(&text, stage), scalar_transform(&text, stage));
                }
            }
        }
    }
}

#[test]
fn generated_mask_matches_every_mapping() {
    for (stage, flag) in [
        (&VARIANT, Transform::VARIANT),
        (&DELETE, Transform::DELETE),
        (&NORMALIZE, Transform::NORMALIZE),
        (&ROMANIZE, Transform::ROMANIZE),
        (&ROMANIZE_COMPACT, Transform::ROMANIZE_COMPACT),
        (&EMOJI, Transform::EMOJI),
        (&DIACRITIC, Transform::DIACRITIC),
        (&CONFUSABLE, Transform::CONFUSABLE),
        (&DIGIT, Transform::DIGIT),
    ] {
        assert_eq!(stage.flag, flag);
        let mut mapped = String::new();
        for code in 0..=0x10ffff {
            let Some(ch) = char::from_u32(code as u32) else {
                continue;
            };
            let expected = lookup_safe(stage, code);
            let mask = scalar_mask(ch);
            if flag == Transform::NORMALIZE {
                assert_eq!(
                    mask & crate::views::flags::NON_ASCII_NORMALIZE_KEY != 0,
                    !ch.is_ascii() && expected.is_some()
                );
                assert_eq!(
                    mask & crate::views::NON_SEPARATOR_FOLD != 0,
                    !ch.is_ascii()
                        && expected.is_some_and(|value| {
                            !value.is_ascii() || value.bytes().any(|b| b.is_ascii_alphanumeric())
                        })
                );
                assert_eq!(
                    mask & crate::views::NON_ASCII_FOLD != 0,
                    expected.is_some_and(|value| !value.is_ascii())
                );
                let word = |c: char| c == '_' || c.is_alphanumeric();
                assert_eq!(
                    mask & crate::views::NON_ASCII_OR_EDGE_FOLD != 0,
                    expected.is_some_and(|value| {
                        !value.is_ascii()
                            || value.chars().next().is_some_and(|c| word(c) != word(ch))
                            || value
                                .chars()
                                .next_back()
                                .is_some_and(|c| word(c) != word(ch))
                    }),
                    "{ch:?}"
                );
            }
            assert_eq!(mask & stage.flag.bits() != 0, expected.is_some());
            assert_eq!(stage.replacement(ch), expected);
            if expected.is_some() {
                mapped.push(ch);
            }
        }
        assert_eq!(transform(&mapped, stage), scalar_transform(&mapped, stage));
    }
}

#[test]
fn contextual_mapping_keys_cover_modifier_and_deletion_overrides() {
    for ch in char::MIN..=char::MAX {
        let code = ch as usize;
        let emoji = lookup_safe(&EMOJI, code);
        let romanized = if emoji == Some("") {
            Some("")
        } else {
            lookup_safe(&ROMANIZE, code)
        };
        assert_eq!(ROMANIZE_WITH_EMOJI.replacement(ch), romanized);
        assert_eq!(
            COMBINING_MARKS.replacement(ch),
            lookup_safe(&DIACRITIC, code).filter(|s| s.is_empty())
        );
        for stage in [&NORMALIZE_KEEP_EMOJI, &DELETE_KEEP_EMOJI] {
            assert_eq!(
                stage.replacement(ch),
                lookup_safe(stage, code).filter(|_| emoji.is_none())
            );
        }
    }
}

#[test]
fn ascii_delete_all_masks_and_tails() {
    let mut buffer = TextBuffer::default();
    for mask in 0u16..256 {
        for tail in 0..8 {
            let mut text = String::from("!");
            for lane in 0..8 {
                text.push(if mask & (1 << lane) != 0 {
                    char::from(b'a' + lane)
                } else {
                    '!'
                });
            }
            // Exercise every mask inside the vector path.
            text = text.repeat(16);
            text.push_str(&"0!a?".repeat(2)[..tail]);
            assert_eq!(
                transform_with(&text, &DELETE, &mut buffer),
                scalar_transform(&text, &DELETE)
            );
        }
    }
    for byte in 0u8..=127 {
        let text: String = (0..257)
            .map(|i| char::from(if i % 3 == 0 { byte } else { (i % 128) as u8 }))
            .collect();
        assert_eq!(
            transform_with(&text, &DELETE, &mut buffer),
            scalar_transform(&text, &DELETE)
        );
    }
    for len in [0, 127, 128, 129, 32768, 32769] {
        for text in [
            "a".repeat(len),
            "!".repeat(len),
            format!("{}!", "a".repeat(len)),
            format!("!{}", "a".repeat(len)),
        ] {
            assert_eq!(
                transform_with(&text, &DELETE, &mut buffer),
                scalar_transform(&text, &DELETE)
            );
        }
    }
}

#[test]
fn prefix_filter_never_skips_a_mapped_scalar() {
    // Check generated membership even if no vector backend is available.
    const TABLES: &[u8; 256 * 16] =
        include_bytes!(concat!(env!("OUT_DIR"), "/transform_prefix.bin"));
    let mut source = String::with_capacity(256);
    for (code, &mask) in SCALAR_MASK.iter().enumerate() {
        let mut keys = u16::from_le_bytes(mask);
        if keys == 0 {
            continue;
        }
        let ch = char::from_u32(code as u32).unwrap();
        source.clear();
        let at = code % 128;
        source.extend(std::iter::repeat_n('a', at));
        source.push(ch);
        source.extend(std::iter::repeat_n('a', 128 - at));
        while keys != 0 {
            let bit = 1 << keys.trailing_zeros();
            let bytes = &source.as_bytes()[at..];
            let mask = TABLES[256 * keys.trailing_zeros() as usize + usize::from(bytes[0])];
            if ch.is_ascii() {
                assert_eq!(mask, u8::MAX);
            } else {
                let class = (bytes[1] >> 3) & 7;
                assert_ne!(mask & (1 << class), 0, "{ch:?}, {bit}");
            }
            let suffix = untested(&source, bit);
            assert!(suffix.len() >= source.len() - at, "{ch:?}, {bit}, {at}");
            keys &= keys - 1;
        }
    }
}

#[test]
fn prefix_fallback_preserves_edits_and_offsets() {
    for lead in 0..65 {
        let text = format!(
            "{}{}{}{}",
            "a".repeat(lead),
            "山вü".repeat(23),
            "A-臺𝓐🍁".repeat(9),
            "β".repeat(60)
        );
        for mapping in [
            &NORMALIZE,
            &DELETE,
            &VARIANT,
            &ROMANIZE_WITH_EMOJI,
            &EMOJI,
            &CONFUSABLE,
        ] {
            let expected = text.char_indices().filter_map(|(i, ch)| {
                mapping
                    .replacement(ch)
                    .map(|value| (i, i + ch.len_utf8(), value))
            });
            assert!(edits(&text, mapping).eq(expected));
        }
    }
}

#[test]
fn transform_masks_match_scalar_checks_at_word_and_vector_boundaries() {
    use crate::views::flags::NON_ASCII_NORMALIZE_KEY;
    let masks = [
        crate::views::NON_ASCII_OR_EDGE_FOLD,
        crate::views::NON_SEPARATOR_FOLD,
        NON_ASCII_NORMALIZE_KEY,
        Transform::VARIANT.bits(),
        Transform::ROMANIZE.bits(),
        Transform::NORMALIZE.bits(),
        Transform::DELETE.bits(),
        Transform::VARIANT.bits() | NON_ASCII_NORMALIZE_KEY,
    ];
    for pad in [0, 8, 24, 56, 120, 128, 248] {
        for lane in 0..8 {
            for key in [
                "ß",
                "ﬃ",
                "𝕒",
                "字",
                "💡",
                "ααaß",
                "中💡xＡ",
                "，：？",
                "＿",
                "⒈",
                "。①",
                "éß",
                "A-",
            ] {
                for tail in [0, 1, 8, 72] {
                    let input = format!("{}{key}{}", "a".repeat(pad + lane), "b".repeat(tail));
                    for bits in masks {
                        let first = input.find(|c| scalar_mask(c) & bits != 0);
                        assert_eq!(changed_suffix(&input, bits), first.map(|i| &input[i..]));
                        let expected = first.is_some();
                        assert_eq!(
                            may_change(&input, bits),
                            expected,
                            "{bits} {pad} {lane} {key} {tail}"
                        );
                    }
                }
            }
        }
    }
}
