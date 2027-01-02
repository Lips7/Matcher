use super::PrefixIndex;
use crate::{Matcher, Transform};

#[test]
fn prefix_matches_literal_search() {
    let mut words: Vec<String> = [
        "中文",
        "中文a",
        "中文ab",
        "中文词",
        "中文词语",
        "文词语",
        "你好😀",
        "你好😀中",
        "你好😀中a",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    words.extend((0x5000..0x5000 + 160).map(|n| format!("{}文", char::from_u32(n).unwrap())));
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (i, word)| {
            builder.add_literal(1000 - i as u32, Transform::NONE, word.as_str())
        })
        .build()
        .unwrap();
    assert!(matches!(
        matcher.compiled.plain_rules().unwrap().scan,
        crate::compiler::PlainIndex::Prefix(_)
    ));

    let dense = "中文词中文a中文ab".repeat(700);
    let docs = ["", "🙂", "中文", &dense, "中文a", "中文ab", "x", "🙂中文词"];
    assert_eq!(
        matcher.batch_is_match(&docs),
        docs.map(|s| matcher.is_match(s))
    );
    assert_eq!(matcher.batch_find(&docs), docs.map(|s| matcher.find(s)));
    assert_eq!(
        matcher.batch_find_all(&docs),
        docs.map(|s| matcher.find_all(s))
    );
    let tie = matcher.find("你好😀中a").unwrap();
    assert_eq!((tie.start, tie.end), (0, "你好😀".len()));
    for padding in (0..8).chain([63, 64, 65, 511]) {
        for tail in ["", "中", "中文", "中文a", "中文ab", "中文词", "🙂"] {
            let text = format!(
                "{}🙂中文ab中文词语 中文a {}文{}文 你好😀中a 中文ab{tail}",
                "x".repeat(padding),
                char::from_u32(0x5000 + 13).unwrap(),
                char::from_u32(0x5000 + 159).unwrap(),
            );
            let mut expected: Vec<_> = words
                .iter()
                .enumerate()
                .filter_map(|(i, word)| {
                    text.find(word.as_str())
                        .map(|start| (1000 - i as u32, start, start + word.len()))
                })
                .collect();
            let first = expected.iter().map(|&(id, a, b)| (a, b, id)).min();
            assert_eq!(matcher.find(&text).map(|h| (h.start, h.end, h.id)), first);
            assert_eq!(matcher.is_match(&text), first.is_some());
            let any = matcher.find_any(&text);
            assert_eq!(any.is_some(), first.is_some());
            assert!(any.is_none_or(|id| expected.iter().any(|h| h.0 == id)));
            expected.sort_unstable();
            let mut ids = matcher.match_ids(&text);
            ids.sort_unstable();
            assert_eq!(ids, expected.iter().map(|hit| hit.0).collect::<Vec<_>>());
            let mut positions: Vec<_> = matcher
                .find_all(&text)
                .into_iter()
                .map(|hit| (hit.id, hit.start, hit.end))
                .collect();
            positions.sort_unstable();
            assert_eq!(positions, expected, "{text}");
        }
    }
}

#[test]
fn clustered_initials_use_full_keys_and_preserve_tail_matches() {
    let words: Vec<_> = (0..1024)
        .map(|i| {
            let first = char::from_u32(0x4e00 + i % 128).unwrap();
            let second = char::from_u32(0x5200 + i / 128).unwrap();
            let third = char::from_u32(0x5400 + i % 31).unwrap();
            format!("{first}{second}{third}")
        })
        .collect();
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_literal(i as u32, Transform::NONE, word)
        })
        .build()
        .unwrap();
    let crate::compiler::PlainIndex::Prefix(index) = &matcher.compiled.plain_rules().unwrap().scan
    else {
        panic!("expected a prefix index");
    };
    assert!(index.long_filter);
    for padding in 0..8 {
        let prefix = format!("🙂{}{}错", "词".repeat(padding), &words[42][..6]);
        assert!(!matcher.is_match(&prefix));
        let text = format!("{prefix}{}", words[42]);
        assert_eq!(matcher.match_ids(&text), [42]);
        assert_eq!(
            matcher.find(&text).unwrap().range(),
            prefix.len()..text.len()
        );
    }
}

#[test]
fn rejects_unselective_or_ineligible_dictionaries() {
    let shared: Vec<_> = (0..128).map(|i| format!("中文词{i:03}")).collect();
    let words: Vec<_> = shared.iter().map(String::as_str).collect();
    assert!(PrefixIndex::build(&words).is_none());

    let valid: Vec<_> = (0x5000..0x5000 + 128)
        .map(|n| format!("{}文", char::from_u32(n).unwrap()))
        .collect();
    let mut words: Vec<_> = valid.iter().map(String::as_str).collect();
    assert!(PrefixIndex::build(&words).is_none());
    let narrow: Vec<_> = (0..128)
        .map(|i| format!("中{}", char::from_u32(0x5000 + i).unwrap()))
        .collect();
    assert!(PrefixIndex::build(&narrow.iter().map(String::as_str).collect::<Vec<_>>()).is_none());
    words[0] = "一二";
    assert!(PrefixIndex::build(&words).is_some());
    assert!(PrefixIndex::build(&words[..127]).is_none());
    for invalid in ["abc", "中a", "🙂文"] {
        words[0] = invalid;
        assert!(PrefixIndex::build(&words).is_none());
    }
}

#[test]
fn one_shared_scalar_keeps_overlaps_and_the_last_possible_start() {
    let mut words: Vec<_> = (0..512)
        .map(|i| format!("字{}尾{}", char::from_u32(0x5100 + i).unwrap(), i % 7))
        .collect();
    words.extend([
        "字字字".to_owned(),
        "字字字字".to_owned(),
        "字字尾".to_owned(),
    ]);
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (id, w)| {
            b.add_literal(id as u32, Transform::NONE, w.as_str())
        })
        .build()
        .unwrap();
    let crate::compiler::PlainIndex::Prefix(index) = &matcher.compiled.plain_rules().unwrap().scan
    else {
        panic!("expected a prefix index")
    };
    assert!(index.shared.is_some());
    for pad in ["", "字", "🙂字", "字字", "abc", &"x".repeat(8192)] {
        for tail in ["", "字", "字字", "字字字字尾", "字字尾", &words[25]] {
            let text = format!("{pad}{tail}");
            let mut expected: Vec<_> = words
                .iter()
                .enumerate()
                .filter_map(|(id, w)| {
                    text.find(w)
                        .map(|start| (start, start + w.len(), id as u32))
                })
                .collect();
            expected.sort_unstable();
            let mut actual: Vec<_> = matcher
                .find_all(&text)
                .into_iter()
                .map(|m| (m.start, m.end, m.id))
                .collect();
            actual.sort_unstable();
            assert_eq!(actual, expected);
            assert_eq!(
                matcher.find(&text).map(|m| (m.start, m.end, m.id)),
                expected.first().copied()
            );
        }
    }
}

#[test]
fn triple_starts_handles_borrows_and_lane_order() {
    for mask in 0..=255u8 {
        for byte in 0..=255u8 {
            let bytes: [u8; 8] =
                std::array::from_fn(|i| if mask & (1 << i) == 0 { byte } else { 0xef });
            let expected = bytes.iter().enumerate().fold(0u64, |bits, (i, b)| {
                bits | (u64::from(b >> 4 == 14) << (8 * i + 7))
            });
            assert_eq!(super::triple_starts(u64::from_le_bytes(bytes)), expected);
        }
    }
}

#[test]
fn dense_and_sparse_prefix_blocks_agree_at_every_alignment() {
    let mut words: Vec<_> = (0x5000..0x5080)
        .map(|n| format!("{}文", char::from_u32(n).unwrap()))
        .collect();
    words.extend(["中文", "文中", "中文中"].map(str::to_owned));
    words.sort_unstable();
    let text = words.concat();
    let ends: Vec<_> = words
        .iter()
        .scan(0, |end, w| {
            *end += w.len() as u32;
            Some(*end)
        })
        .collect();
    let patterns = super::Patterns {
        text: &text,
        ends: &ends,
    };
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    let index = PrefixIndex::build(&words).unwrap();
    for pad in 0..9 {
        for left in ["x", "á", "中", "😀"] {
            for right in ["x", "á", "文", "😀"] {
                let doc = format!("{}中文中{left}中文中{right}中文中", ".".repeat(pad));
                let mut got = Vec::new();
                let _ = index.visit(patterns, &doc, |id, r| {
                    got.push((r.start, r.end, id));
                    std::ops::ControlFlow::<()>::Continue(())
                });
                let mut expected = Vec::new();
                for (start, _) in doc.char_indices() {
                    for (id, word) in words.iter().enumerate() {
                        if doc[start..].starts_with(word) {
                            expected.push((start, start + word.len(), id));
                        }
                    }
                }
                assert_eq!(got, expected, "{doc}");
            }
        }
    }
}

#[test]
fn two_scalar_keys_ignore_following_bytes() {
    let mut input = *b"12345600";
    let expected = super::short_key(&input[..6]);
    for tail in 0..=u16::MAX {
        input[6..].copy_from_slice(&tail.to_le_bytes());
        assert_eq!(super::short_key(&input[..7]), expected);
        assert_eq!(super::short_key(&input), expected);
    }
}

#[test]
fn prefix_routes_cover_bucket_collision_and_short_tail() {
    let mut words: Vec<_> = (0..123)
        .map(|i| {
            format!(
                "{}{}",
                char::from_u32(0x5000 + i).unwrap(),
                char::from_u32(0x7000 + i).unwrap()
            )
        })
        .collect();
    words.extend(["一怀", "一怀奓", "中文", "中文词", "乙安终"].map(str::to_owned));
    words.sort_unstable();
    let refs: Vec<_> = words.iter().map(String::as_str).collect();
    let index = PrefixIndex::build(&refs).unwrap();
    assert!(!index.long_filter);
    let bucket = |s: &str, l: &str| {
        (
            index.hash(super::short_key(s.as_bytes())) >> super::HEAD_SHIFT,
            index.hash(super::long_key(l.as_bytes())) >> super::HEAD_SHIFT,
        )
    };
    let mut packed = String::new();
    let ends: Vec<_> = words
        .iter()
        .map(|word| {
            packed.push_str(word);
            packed.len() as u32
        })
        .collect();
    let patterns = super::Patterns {
        text: &packed,
        ends: &ends,
    };
    let id = |word: &str| words.binary_search_by(|w| w.as_str().cmp(word)).unwrap();
    for (short, long, collide) in [("一怀", "一怀奓", true), ("中文", "中文词", false)] {
        let (short_bucket, long_bucket) = bucket(short, long);
        assert_eq!(short_bucket == long_bucket, collide);
        let mut got = Vec::new();
        let _ = index.visit(patterns, long, |id, span| {
            got.push((id, span));
            std::ops::ControlFlow::<()>::Continue(())
        });
        assert_eq!(
            got,
            vec![(id(short), 0..short.len()), (id(long), 0..long.len())]
        );
        assert_eq!(
            index.first(patterns, long).map(|hit| hit.pattern),
            Some(id(short))
        );
    }
    assert!(index.first(patterns, "乙安").is_none());
}

#[test]
fn split_prefix_bounds_collision_chains() {
    let mut words: Vec<_> = (0x5000..0x5100)
        .map(|n| format!("{}文", char::from_u32(n).unwrap()))
        .chain((0..65).map(|i| format!("测试词{i:02}")))
        .collect();
    words.sort_unstable();
    let words: Vec<_> = words.iter().map(String::as_str).collect();
    assert!(PrefixIndex::build_at(&words[..words.len() - 1], 137).is_some());
    assert!(PrefixIndex::build_at(&words, 137).is_none());
}

#[test]
fn continuation_probe_preserves_spans_through_dense_and_partial_blocks() {
    use std::ops::ControlFlow;

    // U+1861 encodes as E1 A1 A1. All three bytes have equal low
    // six bits, so the eighth candidate lies inside a scalar.
    let dense = "\u{1861}\u{1861}";
    let mut words: Vec<_> = (0..124)
        .map(|i| format!("{}文", char::from_u32(0x5000 + i).unwrap()))
        .collect();
    words.extend([dense, "中文", "中文x", "文中"].map(str::to_owned));
    words.sort_unstable();
    let refs: Vec<_> = words.iter().map(String::as_str).collect();
    let filtered = PrefixIndex::filtered(&refs);
    assert_eq!(
        filtered.is_some(),
        crate::search::simd::Backend::detect().is_some_and(|b| b.rows() == 64),
    );
    let ordinary = PrefixIndex::build(&refs).unwrap();
    assert_eq!(
        ordinary.filters_starts(),
        filtered.is_some() && !cfg!(target_arch = "aarch64"),
    );
    assert!(!ordinary.long_filter);
    let text = words.concat();
    let ends: Vec<_> = words
        .iter()
        .scan(0u32, |end, word| {
            *end += word.len() as u32;
            Some(*end)
        })
        .collect();
    let patterns = super::Patterns {
        text: &text,
        ends: &ends,
    };
    let repeated = dense.repeat(36);
    if let Some(filter) = filtered
        .as_ref()
        .and_then(|index| index.continuations.as_ref())
    {
        let end = filter.scan::<()>(repeated.as_bytes(), |_| ControlFlow::Continue(()));
        assert_eq!(end, ControlFlow::Continue(7));
        assert!(!repeated.is_char_boundary(7));
    }
    let check = |sample: &str| {
        let mut expected = Vec::new();
        for (start, _) in sample.char_indices() {
            for (id, &word) in refs.iter().enumerate() {
                if sample[start..].starts_with(word) {
                    expected.push((start, start + word.len(), id));
                }
            }
        }
        for index in std::iter::once(&ordinary).chain(&filtered) {
            let mut actual = Vec::new();
            let result = index.visit::<()>(patterns, sample, |id, r| {
                actual.push((r.start, r.end, id));
                ControlFlow::Continue(())
            });
            assert!(result.is_continue());
            assert_eq!(actual, expected);
            let stopped = index.visit(patterns, sample, |id, r| {
                ControlFlow::Break((r.start, r.end, id))
            });
            assert_eq!(stopped.break_value(), expected.first().copied());
        }
    };
    check(&text);
    check(&repeated);
    for pad in 0..=130 {
        let left = ".".repeat(pad);
        // 席 and 中 differ in the leading byte, which is not probed.
        check(&format!("{left}席文"));
        check(&format!("{left}中文"));
        check(&format!("{left}🍒中文中文x文中"));
    }
}

#[test]
fn standalone_prefix_requires_an_available_continuation_filter() {
    let mut words = [
        "一文", "上海", "冬雪", "北京", "夏日", "山川", "春天", "秋季",
    ];
    words.sort_unstable();
    assert!(PrefixIndex::filtered(&words[..7]).is_none());
    let index = PrefixIndex::filtered(&words);
    let available = crate::search::simd::Backend::detect().is_some_and(|b| b.rows() >= 32);
    assert_eq!(index.is_some(), available);
    if let Some(index) = index {
        assert!(index.filters_starts());
        assert!(index.shared.is_none());
        // Both continuation bytes collide in a 32-row table.
        let mut sample = "䘠文".repeat(51);
        let start = sample.len();
        sample.push_str("一文");
        let text = words.concat();
        let ends: Vec<_> = (1..=8).map(|i| 6 * i).collect();
        let mut spans = Vec::new();
        let result = index.visit::<()>(
            super::Patterns {
                text: &text,
                ends: &ends,
            },
            &sample,
            |id, span| {
                spans.push((words[id], span));
                std::ops::ControlFlow::Continue(())
            },
        );
        assert!(result.is_continue());
        assert_eq!(spans, [("一文", start..sample.len())]);
    }
}
