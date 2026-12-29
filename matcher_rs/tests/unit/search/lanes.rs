use aho_corasick::{AhoCorasick, AhoCorasickKind};

use super::super::{Backend, Index};
use super::{BLOCK, LANES};
use crate::{Matcher, Transform};

#[test]
fn witness_tail_covers_overlap_and_lane_boundaries() {
    let long = format!("{}Q", "X".repeat(64));
    let words = ["needle", "bridge", "中🙂", "abc", "bc", &long];
    let index = Index::build(&words, false).unwrap();
    let max_len = words.iter().map(|w| w.len()).max().unwrap();
    let checked = 128usize;
    for extra in 0..LANES {
        let len = 4096 + extra;
        let rest_start = checked.saturating_sub(max_len - 1);
        let stride = (len - rest_start - (max_len - 1)) / LANES;
        let mut boundaries = vec![checked, len];
        boundaries.extend((1..LANES).map(|lane| rest_start + lane * stride));
        let width = len - rest_start - (LANES - 1) * stride;
        boundaries.extend((0..LANES - 1).map(|lane| rest_start + lane * stride + width));
        let miss = vec![b'~'; len];
        assert_eq!(index.witness_tail(&miss, checked), None);
        for boundary in boundaries {
            for word in words {
                for before in [0, 1, word.len() / 2, word.len()] {
                    let Some(start) = boundary.checked_sub(before) else {
                        continue;
                    };
                    if start + word.len() > len || start + word.len() <= checked {
                        continue;
                    }
                    let mut bytes = miss.clone();
                    bytes[start..start + word.len()].copy_from_slice(word.as_bytes());
                    let found = index.witness_tail(&bytes, checked);
                    assert!(found.is_some(), "len={len} start={start} word={word}");
                    let id = found.unwrap();
                    assert!(
                        bytes[rest_start..]
                            .windows(words[id].len())
                            .any(|part| part == words[id].as_bytes())
                    );
                }
            }
        }
        // The longest word starts at the first byte retained after the probe.
        let mut crossing = miss;
        let start = checked - (max_len - 1);
        crossing[start..start + max_len].copy_from_slice(long.as_bytes());
        assert_eq!(
            index.witness_tail(&crossing, checked),
            Some(words.len() - 1)
        );
        crossing[checked + stride - 5..checked + stride + 1].copy_from_slice(b"needle");
        assert!(matches!(
            index.witness_tail(&crossing, checked),
            Some(0 | 5)
        ));
    }
}

#[test]
fn group_prefilter_distinguishes_dense_tail_from_local_burst() {
    let words: Vec<_> = (0..128).map(|i| format!("word{i:03}!")).collect();
    let literals: Vec<_> = words.iter().map(String::as_str).collect();
    let index = Index::build(&literals, false).unwrap();
    let prefix = ".".repeat(4096);
    let burst = format!("{prefix}{}{}", words[0].repeat(32), ".".repeat(3840));
    let dense = format!("{prefix}{}", words[0].repeat(512));
    assert!(index.blocks(&burst, true).is_none());
    assert!(index.blocks(&dense, true).is_some());
    assert!(index.plain_blocks(&dense).is_none());
}

#[test]
fn group_probe_keeps_partial_matches_across_windows() {
    let index = Index::build(&["needle", "ffi", "bridge"], false).unwrap();
    let mut text = " filler".repeat(1024);
    for end in [64, 256, 4096] {
        text.replace_range(end - 3..end + 3, "needle");
    }
    let mut hits = Vec::new();
    let _: std::ops::ControlFlow<()> = index.group_hits(&text, |_, span| {
        hits.push(span);
        std::ops::ControlFlow::Continue(())
    });
    assert_eq!(hits, [61..67, 253..259, 4093..4099]);
}

#[test]
fn ordered_blocks_match_reference_and_fallback() {
    let mut words: Vec<String> = ["a", "b", "c", "d", "ab", "abc", "bc", "中", "中abc"]
        .map(str::to_owned)
        .into();
    words.extend((0..120).map(|i| format!("P{i:03}")));
    words.push("Z".repeat(64));
    let refs: Vec<_> = words.iter().map(String::as_str).collect();
    let index = Index::build(&refs, false).unwrap();
    assert!(matches!(
        &index,
        Index::Automaton {
            index: Backend::Dfa(_),
            ..
        }
    ));
    let reference = AhoCorasick::builder()
        .kind(Some(AhoCorasickKind::DFA))
        .prefilter(false)
        .build(&refs)
        .unwrap();
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (id, w)| {
            b.add_expression(id as u32, Transform::NONE, w.as_str())
        })
        .build()
        .unwrap();
    assert!(index.plain_blocks("").is_none());
    assert!(index.plain_blocks(&"x".repeat(4095)).is_none());
    assert!(index.plain_blocks(&"x".repeat(4096)).is_some());

    // With just one pattern length left, all lanes start at zero.
    let head = "Z".repeat(4096);
    let mut hits = super::LaneHits::empty();
    assert!(
        index
            .plain_blocks(&head)
            .unwrap()
            .scan_block(0, 64, &mut hits)
    );
    let dfa = index.dfa().unwrap();
    let outputs: Vec<_> = hits
        .iter()
        .flat_map(|(state, end)| dfa.outputs(state).map(move |id| (id, end)))
        .collect();
    assert_eq!(outputs, [(words.len() - 1, 64)]);

    let mut docs = vec![
        "x".repeat(8192),
        // A 64-byte pattern leaves 63 bytes of overlap. The next
        // window starts at byte 961, inside the emoji.
        format!("{}🙂{}P042", "x".repeat(960), "x".repeat(4096)),
        format!("{}{}a{}", "x".repeat(961), "Z".repeat(64), "x".repeat(4096)),
        format!(
            "{}{}P042{}{}",
            "中".repeat(16),
            "~".repeat(4096),
            "~".repeat(4096),
            "中".repeat(16)
        ),
        format!(
            "{}P042{}{}",
            "~".repeat(32),
            "~".repeat(4096),
            "中".repeat(16)
        ),
        format!(
            "{}P042{}{}",
            "中".repeat(16),
            "~".repeat(4096),
            "~".repeat(32)
        ),
    ];
    // Repeated visits to one accepting state emit both suffixes each
    // time for counted groups, but only the first span per literal.
    docs.push("abc_________".repeat(512));
    // Exercise every remainder and both sides of each lane's ownership
    // boundary. A crossing word must be emitted once, in end order.
    for extra in 0..LANES {
        let len = BLOCK - LANES + extra;
        let stride = (len - 63) / LANES;
        let width = len - (LANES - 1) * stride;
        let mut bytes = vec![b'x'; len];
        bytes[0] = b'a'; // Keep the prefix filter at offset zero.
        for lane in 0..LANES - 1 {
            let boundary = width + lane * stride;
            if (lane + extra) % 2 == 0 {
                bytes[boundary - 2..boundary + 4].copy_from_slice("中abc".as_bytes());
            } else {
                // The first end owned by the next lane needs all 63 warm-up bytes.
                bytes[boundary - 63..=boundary].fill(b'Z');
            }
        }
        bytes[len - 4..].copy_from_slice(b"P119");
        docs.push(String::from_utf8(bytes).unwrap());
        // Cross a block boundary before a short final block.
        docs.push(format!(
            "a{}{}{}P119",
            "x".repeat(BLOCK - 33),
            "Z".repeat(64),
            "a".repeat(28 + extra)
        ));
    }
    for extra in 0..=3 {
        let len = 2 * BLOCK + extra;
        let mut bytes = vec![b'x'; len];
        bytes[0] = b'a';
        bytes[BLOCK - 32..BLOCK + 32].fill(b'Z');
        bytes[len - 4..].copy_from_slice(b"P119");
        docs.push(String::from_utf8(bytes).unwrap());
    }
    // Overflow in block two replays P042, which ended in block one.
    let dense = format!(
        "{}P042{}{}P119",
        "x".repeat(8192 - 4),
        "x".repeat(100),
        "abc".repeat(2400)
    );
    let blocks = index.plain_blocks(&dense).unwrap();
    let mut hits = super::LaneHits::empty();
    assert!(blocks.scan_block(0, 8192, &mut hits));
    assert!(!blocks.scan_block(8192, dense.len(), &mut hits));
    docs.push(dense);
    // Overflow after the first block. The long word starts before replay,
    // then successive states share a suffix chain. Keep late IDs as well.
    docs.push(format!(
        "{}{}{}{}P119",
        ".".repeat(super::BLOCK - 32),
        "Z".repeat(64),
        "a".repeat(super::BLOCK),
        "中abcabc".repeat(2000)
    ));
    for text in &docs {
        let expected: Vec<_> = reference
            .find_overlapping_iter(text)
            .map(|h| (h.pattern().as_usize(), h.range()))
            .collect();
        let first = expected
            .iter()
            .map(|(id, span)| crate::search::Hit::new(span.start, span.end, *id))
            .min_by_key(|hit| (hit.start, hit.end, hit.pattern));
        assert_eq!(index.earliest_pattern(text), first);
        let mut delivered = Vec::new();
        let witness = index.any_pattern(text);
        assert_eq!(witness.is_some(), !expected.is_empty());
        if let Some(id) = witness {
            assert!(expected.iter().any(|(pattern, _)| *pattern == id));
        }
        let _: std::ops::ControlFlow<()> = index.plain_blocks(text).unwrap().visit(|id, range| {
            delivered.push((id, range));
            std::ops::ControlFlow::Continue(())
        });
        assert_eq!(delivered, expected);
        let mut output = vec![u32::MAX];
        matcher.match_ids_into(text, &mut output);
        assert_eq!(output, matcher.match_ids(text));
        let mut earliest = std::collections::BTreeMap::new();
        for (id, span) in expected {
            earliest.entry(id as u32).or_insert(span);
        }
        output.sort_unstable();
        assert!(output.iter().copied().eq(earliest.keys().copied()));
        let mut spans = matcher.find_all(text);
        spans.sort_unstable_by_key(|m| m.id);
        assert!(
            spans
                .into_iter()
                .map(|m| (m.id, m.start..m.end))
                .eq(earliest)
        );
    }
    let long_word = "Z".repeat(65);
    let mut long_words = refs.clone();
    long_words.push(&long_word);
    let long = Index::build(&long_words, false).unwrap();
    assert!(matches!(&long, Index::Automaton { max_len: 65, .. }));
    assert!(long.plain_blocks(&"x".repeat(8192)).is_none());
}

#[test]
fn wide_ids_and_last_byte_survive_lane_packing_and_replay() {
    let mut words = vec!["a", "b", "c", "d"];
    let rest: Vec<_> = (0..65536).map(|i| format!("x{i:04x}")).collect();
    words.extend(rest.iter().map(String::as_str));
    let index = Index::build(&words, false).unwrap();
    for fill in ['.', 'a'] {
        let mut text = ".".repeat(super::BLOCK - 5);
        text.push_str("xffff");
        text.extend(std::iter::repeat_n(fill, super::BLOCK - 5));
        text.push_str("xffff");
        let mut got = Vec::new();
        let _: std::ops::ControlFlow<()> = index.plain_blocks(&text).unwrap().visit(|id, span| {
            got.push((id, span));
            std::ops::ControlFlow::Continue(())
        });
        let mut expected = vec![(words.len() - 1, super::BLOCK - 5..super::BLOCK)];
        if fill == 'a' {
            expected.extend((super::BLOCK..text.len() - 5).map(|i| (0, i..i + 1)));
        }
        expected.push((words.len() - 1, text.len() - 5..text.len()));
        assert_eq!(got, expected);
    }
}

#[test]
fn group_ids_preserve_multiplicity_and_short_circuit_at_lane_seams() {
    use std::ops::ControlFlow;

    for words in [
        &["a", "b", "c", "d", "aa", "baa", "abcbaa"][..],
        &["b", "ba", "baa", "bba", "bbbaa"],
        &["prefix", "prefixa", "prefixab", "prefixabc"],
        &["é", "中", "あ", "🦀", "中é", "あ中é", "中中"],
    ] {
        let index = Index::build(words, false).unwrap();
        let dfa = index.dfa().unwrap();
        let longest = words.iter().max_by_key(|w| w.len()).unwrap();
        let reference = AhoCorasick::builder()
            .kind(Some(AhoCorasickKind::DFA))
            .prefilter(false)
            .build(words)
            .unwrap();
        assert_eq!(dfa.can_split(64), matches!(words[0], "a" | "é"));
        for len in [
            63, 64, 65, 66, 67, 127, 128, 129, 383, 384, 385, 767, 768, 769, 4095, 4096, 4097,
            8191, 8192, 8193, 8575, 8576, 8577,
        ] {
            let seam = |lanes| {
                let mut bytes = vec![b'.'; len];
                let stride = (len - (longest.len() - 1)) / lanes;
                // An initial hit keeps a prefilter from moving the seams.
                bytes[..longest.len()].copy_from_slice(longest.as_bytes());
                for lane in 1..lanes {
                    // End on the first byte owned by the next lane.
                    let end = len - (lanes - lane) * stride + 1;
                    bytes[end - longest.len()..end].copy_from_slice(longest.as_bytes());
                }
                String::from_utf8(bytes).unwrap()
            };
            let dense = longest.repeat(len / longest.len());
            let tail = format!("{}{longest}", ".".repeat(len - longest.len()));
            for doc in [
                seam(4),
                seam(LANES),
                format!("{}{dense}", ".".repeat(len - dense.len())),
                tail,
            ] {
                let expected: Vec<_> = reference
                    .find_overlapping_iter(&doc)
                    .map(|m| (m.pattern().as_usize(), m.range()))
                    .collect();
                let mut counts = vec![0; words.len()];
                for (id, _) in &expected {
                    counts[*id] += 1;
                }
                for delivery in [
                    super::IdScan::Immediate,
                    super::IdScan::Progressive,
                    super::IdScan::Buffered,
                ] {
                    let early = delivery == super::IdScan::Immediate;
                    for limit in [1, 3, usize::MAX] {
                        let mut got = vec![0; words.len()];
                        let mut n = 0;
                        let result = index.scan_ids(&doc, delivery, |id| {
                            got[id] += 1;
                            n += 1;
                            if n == limit {
                                ControlFlow::Break(n)
                            } else {
                                ControlFlow::Continue(())
                            }
                        });
                        assert_eq!(n, expected.len().min(limit));
                        assert_eq!(result.break_value(), (n == limit).then_some(limit));
                        assert!(got.iter().zip(&counts).all(|(n, total)| n <= total));
                        if n == expected.len() {
                            assert_eq!(got, counts);
                        }

                        let mut ordered = Vec::new();
                        let stop = index.evidence(&doc, early, |id, range| {
                            ordered.push((id, range));
                            if ordered.len() == limit {
                                ControlFlow::Break(limit)
                            } else {
                                ControlFlow::Continue(())
                            }
                        });
                        assert_eq!(stop, result);
                        assert_eq!(ordered, &expected[..n]);
                    }
                }
            }
        }
    }
}

#[test]
fn complete_literal_scans_cut_repeated_suffixes_without_losing_later_words() {
    use std::ops::ControlFlow;

    for depth in [32, 128] {
        let mut words: Vec<_> = (1..=depth).map(|n| "a".repeat(n)).collect();
        words.extend(["ab", "b", "c", "d", "cba", "last"].map(str::to_owned));
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        let index = Index::build(&refs, false).unwrap();
        let matcher = refs
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (id, w)| {
                b.add_literal(id as u32, Transform::NONE, *w)
            })
            .build()
            .unwrap();
        for text in [
            "a".repeat(256),
            format!("{}abcba{}last", ".".repeat(BLOCK - 3), "a".repeat(BLOCK)),
            format!(
                "{}abcba{}last",
                "a...b...".repeat(BLOCK / 8),
                "a".repeat(18)
            ),
        ] {
            let expected: Vec<_> = words
                .iter()
                .map(|word| text.find(word).map(|at| at..at + word.len()))
                .collect();
            let mut seen = vec![false; words.len()];
            let mut got = vec![None; words.len()];
            let mut probes = 0;
            let _: ControlFlow<()> = index.distinct(
                &text,
                |id| {
                    probes += 1;
                    !std::mem::replace(&mut seen[id], true)
                },
                |id, span| {
                    assert!(got[id].replace(span).is_none());
                    ControlFlow::Continue(())
                },
            );
            // At most one old output per matching end, plus all fresh IDs.
            assert!(probes <= text.len() + words.len());
            assert_eq!(got, expected);

            let mut spans = vec![None; words.len()];
            for hit in matcher.find_all(&text) {
                assert!(spans[hit.id as usize].replace(hit.range()).is_none());
            }
            assert_eq!(spans, expected);
            let mut ids = matcher.match_ids(&text);
            ids.sort_unstable();
            assert!(
                ids.into_iter().eq(expected
                    .iter()
                    .enumerate()
                    .filter_map(|(id, span)| span.as_ref().map(|_| id as u32)))
            );
        }
    }
}

#[test]
fn medium_literal_blocks_cover_crossing_ends_and_dense_replay() {
    let mut words = ["a", "abc", "bc", "中abc", "d", "e"]
        .map(str::to_owned)
        .to_vec();
    words.push("Z".repeat(64));
    words.extend((0..1000).map(|i| format!("P{i:03}")));
    let refs: Vec<_> = words.iter().map(String::as_str).collect();
    let index = Index::build(&refs, false).unwrap();

    let minimum = 2 * LANES * 64;
    let limit = super::SHORT_LANES * refs.len();
    for len in [minimum - 1, minimum, limit - 1, limit] {
        let text = ".".repeat(len);
        assert_eq!(
            index.blocks(&text, false).is_some(),
            (minimum..limit).contains(&len)
        );
        assert!(index.plain_blocks(&text).is_none());
    }
    let check = |text: &str| {
        let mut seen = vec![false; refs.len()];
        let mut got = vec![None; refs.len()];
        let _: std::ops::ControlFlow<()> = index.distinct(
            text,
            |id| !std::mem::replace(&mut seen[id], true),
            |id, span| {
                assert!(got[id].replace(span).is_none());
                std::ops::ControlFlow::Continue(())
            },
        );
        for (word, span) in refs.iter().zip(got) {
            assert_eq!(span, text.find(word).map(|i| i..i + word.len()));
        }
    };
    for len in minimum..minimum + LANES {
        let (stride, width) = super::layout::<LANES>(len, 63);
        let mut text = ".".repeat(len);
        // The first owned byte ends a maximum-width match. The next
        // boundary bisects a scalar in a word with matching suffixes.
        text.replace_range(width - 63..=width, &words[6]);
        let split = width + stride;
        text.replace_range(split - 1..split + 5, "中abc");
        text.replace_range(len - 4.., "P999");
        check(&text);
    }
    let dense = format!("{}中abcP999", "a".repeat(3000));
    let blocks = index.blocks(&dense, false).unwrap();
    assert!(!blocks.scan_block(0, dense.len(), &mut super::LaneHits::empty()));
    check(&dense);
}

#[test]
fn ordered_columns_preserve_every_end_and_early_stop() {
    use super::{CAPACITY, Dfa, SHORT_LANES};
    use std::ops::ControlFlow;

    let dfa = Dfa::build(&["a", "aa", "aaa", "b", "c", "d"], false).unwrap();
    let start = 7;
    let len = SHORT_LANES * (CAPACITY + 7) + 3;
    let (stride, width) = super::layout::<SHORT_LANES>(len, dfa.max_pattern_len() - 1);
    for columns in [0, 1, 7, 8, 9, CAPACITY - 1, CAPACITY, CAPACITY + 1, stride] {
        // Every lane-zero step accepts, including the possible replay cut.
        // The skipped prefix must not influence the first accepting state.
        let mut bytes = vec![b'.'; start + len];
        bytes[..start + width].fill(b'a');
        for i in 0..columns {
            // Exactly one buffered column, with a varying subset of lanes.
            let at = start + width + i;
            bytes[at + (i % (SHORT_LANES - 1)) * stride] = b'b';
            if i % 2 == 0 {
                bytes[at] = b'a';
                bytes[at + stride] = b'c';
            }
        }

        let mut state = 0;
        let mut expected = Vec::new();
        for (i, &byte) in bytes.iter().enumerate().skip(start) {
            state = dfa.next_state(state, byte);
            if dfa.is_match(state) {
                expected.push((state, i + 1));
            }
        }
        let replay = width - stride + CAPACITY + 1;
        for stop in [
            1,
            replay - 1,
            replay,
            replay + 1,
            width + 1,
            expected.len(),
            expected.len() + 1,
        ] {
            let mut seen = 0;
            let result = dfa.ordered(&bytes, start, &mut |state, end| {
                assert_eq!(expected.get(seen), Some(&(state, end)), "{columns} columns");
                seen += 1;
                if seen == stop {
                    ControlFlow::Break(end)
                } else {
                    ControlFlow::Continue(())
                }
            });
            assert_eq!(seen, stop.min(expected.len()));
            assert_eq!(result.break_value(), expected.get(stop - 1).map(|x| x.1));
        }
    }
}
