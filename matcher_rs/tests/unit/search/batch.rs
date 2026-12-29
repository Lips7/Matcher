use aho_corasick::{Input, automaton::Automaton, dfa::DFA};

use super::{BatchDfa, Dfa};

#[test]
fn refill_preserves_each_document_overlaps_and_final_states() {
    let words = ["a", "ab", "b", "abc", "bc", "中"];
    let reference = DFA::builder().prefilter(false).build(words).unwrap();
    let dfa = Dfa::build(&words, false).unwrap();
    let docs = [
        "abcabc", "ab", "", "中", "nothing", "a", "xxbc", "abc", "中abc",
    ];
    let mut hits: Vec<Vec<usize>> = vec![Vec::new(); docs.len()];
    let batch = BatchDfa {
        dfa: &dfa,
        skip_ascii: false,
    };
    batch.scan::<true, 0>(&docs, |_, id, dfa, state, _| {
        for pattern in dfa.outputs(state) {
            hits[id].push(pattern);
        }
        false
    });
    for (id, doc) in docs.iter().enumerate() {
        let expected: Vec<_> = reference
            .try_find_overlapping_iter(Input::new(doc))
            .unwrap()
            .map(|hit| hit.pattern().as_usize())
            .collect();
        assert_eq!(hits[id], expected);
    }
    let mut found = vec![false; docs.len()];
    batch.scan::<false, 0>(&docs, |_, id, _, _, _| {
        found[id] = true;
        true
    });
    assert_eq!(
        found,
        docs.map(|doc| reference.try_find(&Input::new(doc)).unwrap().is_some())
    );
}

#[test]
fn witness_tail_keeps_both_partial_states_and_row_offsets() {
    let words = ["abcdef", "猫犬", "j", "k", "m", "n"];
    let reference = DFA::builder().prefilter(false).build(words).unwrap();
    let dfa = Dfa::build(&words, false).unwrap();
    let batch = BatchDfa {
        dfa: &dfa,
        skip_ascii: false,
    };
    // Two short rows finish after four bytes, possibly in the middle of
    // the first pattern or a UTF-8 scalar in either remaining lane.
    let miss = ".".repeat(8200);
    // A six-byte pattern at offsets 62 and 63 ends just at and
    // immediately after the 64-byte witness probe.
    for gap in [0, 1, 3, 4, 62, 63, 64, 512, 4095] {
        let left = format!("{}abcdef{}", ".".repeat(gap), ".".repeat(4096));
        let right = format!("{}猫犬{miss}", ".".repeat(gap));
        for (a, b) in [
            (&left, &right),
            (&miss, &left),
            (&right, &miss),
            (&miss, &miss),
        ] {
            let docs = ["....", a.as_str(), "....", b.as_str()];
            let mut found = [None; 4];
            batch.scan::<false, 0>(&docs, |_, row, dfa, state, end| {
                assert!(found[row].replace((dfa.longest(state), end)).is_none());
                true
            });
            assert_eq!(
                found,
                docs.map(|doc| reference
                    .try_find(&Input::new(doc))
                    .unwrap()
                    .map(|hit| (hit.pattern().as_usize(), hit.end())))
            );
        }
    }
}

#[test]
fn witness_tail_keeps_patterns_crossing_the_probe_and_lane_boundaries() {
    for len in [64, 65, 66, 128] {
        let word = format!("a{}b", "x".repeat(len - 2));
        let dfa = Dfa::build(&[word.as_str(), "j", "k", "m", "n"], false).unwrap();
        assert!(!dfa.filtered());
        let batch = BatchDfa {
            dfa: &dfa,
            skip_ascii: false,
        };
        // Three bytes of padding put the first byte of a long pattern in
        // the original four-lane scan. Later starts exercise lane overlap.
        let miss = ".".repeat(8200);
        for start in [3, 4, 5, 680, 1352, 1360, 1368, 2700, 4095, miss.len() - len] {
            let text = format!("{}{word}{}", &miss[..start], &miss[start + len..]);
            let docs = ["....", &text, "....", &miss];
            let mut found = [None; 4];
            batch.scan::<false, 0>(&docs, |_, row, dfa, state, end| {
                assert!(found[row].replace((dfa.longest(state), end)).is_none());
                true
            });
            assert_eq!(found, [None, Some((0, start + len)), None, None]);
        }
    }
}

#[test]
fn wide_witness_probe_skips_misses_and_keeps_a_shorter_crossing_hit() {
    for width in [65, 128, 257] {
        let word = "x".repeat(width);
        let dfa = Dfa::build(&[word.as_str(), "猫", "j", "k", "m", "n"], false).unwrap();
        assert!(!dfa.filtered());
        let miss = ".".repeat(5 * width);
        // The first byte of the short literal is the last byte of the probe.
        let hit = format!("{}猫{}", &miss[..width - 1], &miss[width + 2..]);
        let mut rest = [&miss.as_bytes()[1..], miss.as_bytes(), hit.as_bytes(), &[]];
        let mut cursors = [dfa.cursor(); 4];
        super::prepare_witnesses(&dfa, &mut cursors, &mut rest);
        // Just below the split threshold the ordinary drain still owns the row.
        assert_eq!(rest[0].len(), miss.len() - 1);
        assert!(rest[1].is_empty());
        let start = hit.len() - rest[2].len();
        let found = rest[2]
            .iter()
            .position(|&b| dfa.is_match(cursors[2].advance(b)));
        assert_eq!(found.map(|i| start + i + 1), Some(width + 2));
    }
}

#[test]
fn repeated_suffix_chains_stop_within_each_document_only() {
    use super::BatchAction;

    let words = ["a", "aa", "aaa", "baaa", "b", "d", "c", "aaax"];
    let dfa = Dfa::build(&words, false).unwrap();
    let reference = DFA::builder().prefilter(false).build(words).unwrap();
    let batch = BatchDfa {
        dfa: &dfa,
        skip_ascii: false,
    };
    let docs = [
        "aaaaaaaaaa",
        "",
        "baaa",
        "aaaaaaabaaa",
        "aaaxbaaabaaa",
        "baaa",
        "aaax",
        "baaa",
        "baaa",
        "baaa",
        "baaa",
        "baaa",
    ];
    let mut visits = vec![0; docs.len()];
    let mut first = vec![vec![None; words.len()]; docs.len()];
    batch.visit(&docs, |_, row, id, start, end| {
        visits[row] += 1;
        if first[row][id].is_some() {
            return BatchAction::SkipSuffixes;
        }
        first[row][id] = Some(start..end);
        BatchAction::Continue
    });
    // The first "a" is new. Only the next two ends introduce new
    // patterns, each followed by one already delivered suffix.
    assert_eq!(visits[0], docs[0].len() + 2);
    for (row, text) in docs.iter().enumerate() {
        let mut expected = vec![None; words.len()];
        for hit in reference
            .try_find_overlapping_iter(Input::new(text))
            .unwrap()
        {
            expected[hit.pattern().as_usize()].get_or_insert(hit.range());
        }
        assert_eq!(first[row], expected);
    }
}

#[test]
fn draining_uneven_rows_preserves_every_end_across_replay() {
    let words = ["b", "abcd", "bc", "c", "d", "猫犬", "犬", "xx"];
    let reference = DFA::builder().prefilter(false).build(words).unwrap();
    let dfa = Dfa::build(&words, false).unwrap();
    let batch = BatchDfa {
        dfa: &dfa,
        skip_ascii: false,
    };
    let dense = "abcd猫犬xx".repeat(80);
    assert!(dfa.can_split(dense.len()));
    // Cut through a pattern, a UTF-8 code point, or a run of suffix hits.
    // Dense later lanes also force the bounded ordered buffer to replay.
    for cut in 1..=16 {
        let short = ".".repeat(cut);
        for n in 1..=3 {
            let mut docs = [short.as_str(); 4];
            docs[..n].fill(&dense);
            let mut hits = [const { Vec::new() }; 4];
            batch.scan::<true, 0>(&docs, |_, row, dfa, state, end| {
                hits[row].extend(dfa.outputs(state).map(|id| (end, id)));
                false
            });
            for (row, text) in docs.iter().enumerate() {
                let expected: Vec<_> = reference
                    .try_find_overlapping_iter(Input::new(text))
                    .unwrap()
                    .map(|hit| (hit.end(), hit.pattern().as_usize()))
                    .collect();
                assert_eq!(hits[row], expected, "row {row} at cut {cut}");
            }
        }
    }
}

#[test]
fn live_witnesses_keep_row_offsets_across_prefix_middle_and_tail() {
    for width in [3, 16, 32, 33, 64, 65] {
        let word = format!("a{}b", "x".repeat(width - 2));
        let dfa = Dfa::build(&[word.as_str(), "j", "k", "m", "n"], false).unwrap();
        assert!(!dfa.filtered());
        let batch = BatchDfa {
            dfa: &dfa,
            skip_ascii: false,
        };
        for len in [511, 512, 513, 4096, 8193] {
            let miss = ".".repeat(len);
            let tail = len - 64;
            for start in [
                256 - width,
                257 - width,
                256,
                257,
                len / 2,
                tail - 1,
                tail,
                tail + 1,
                len - width,
            ] {
                if start + width > len {
                    continue;
                }
                let text = format!("{}{word}{}", &miss[..start], &miss[start + width..]);
                let docs = [
                    text.as_str(),
                    &miss,
                    &miss,
                    &text,
                    &miss,
                    &text,
                    &miss,
                    &text,
                    &text,
                    &miss,
                    &text,
                ];
                let mut found = [None; 11];
                batch.scan::<false, 0>(&docs, |_, row, dfa, state, end| {
                    assert!(found[row].replace((dfa.longest(state), end)).is_none());
                    true
                });
                assert_eq!(
                    found,
                    docs.map(|doc| (doc == text).then_some((0, start + width))),
                    "width={width} len={len} start={start}",
                );
            }
        }
    }
}

#[test]
fn unicode_batches_can_reject_ascii_rows_without_probes() {
    let words = ["中国", "서울", "東京", "εδώ", "город", "בית", "فندق"];
    let dfa = Dfa::build(&words, false).unwrap();
    let batch = BatchDfa {
        dfa: &dfa,
        skip_ascii: true,
    };
    let ascii = "a".repeat(4096);
    let late = format!("{ascii}中国");
    let prefix = format!("中国{ascii}");
    let docs = ["", "東京", &ascii, &late, "şehir", "中国", &ascii, ""];
    assert!(!batch.vector_rows(&docs));
    let mut found = [false; 8];
    batch.exists(&docs, &mut found);
    assert_eq!(found, [false, true, false, true, false, true, false, false]);
    assert!(batch.vector_rows(&[&late, &prefix]));
    let labelled = format!("2026-01-01 {prefix}");
    assert!(batch.vector_rows(&[&ascii, &labelled]));
}
