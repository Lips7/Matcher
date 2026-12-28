use super::*;

#[test]
fn differential_against_direct_suffix_checks() {
    let mut seed = 0x57d0_6321_u32;
    let mut draw = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let alphabet = ['a', 'b', 'c', 'd', '中', '🙂', '\0'];
    for trial in 0..1024 {
        let folded = trial % 2 == 0;
        let size = 1 + draw(alphabet.len());
        let mut generate = |n| (0..n).map(|_| alphabet[draw(size)]).collect::<String>();
        let words: Vec<_> = (0..1 + trial % 29).map(|i| generate(1 + i % 7)).collect();
        let mut text = generate(53);
        text.push_str(&words[0]);
        if folded {
            text.make_ascii_uppercase();
        }
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        let dfa = Dfa::build(&words, folded).unwrap();
        let compact =
            General::with_budget(&words, folded, if trial % 3 == 0 { usize::MAX } else { 0 })
                .unwrap();
        let bytes = text.as_bytes();
        let start = draw(bytes.len() + 1);
        let end = start + draw(bytes.len() - start + 1);
        let mut expected = Vec::new();
        for at in start..end {
            for (id, w) in words.iter().enumerate() {
                if at + w.len() <= end && bytes[at..at + w.len()].eq_ignore_ascii_case(w.as_bytes())
                {
                    expected.push(Hit::new(at, at + w.len(), id));
                }
            }
        }
        expected.sort_by_key(|h| (h.end, h.start, h.pattern));
        let mut got = Vec::new();
        let _: ControlFlow<()> = dfa.occurrences(
            &bytes[..end],
            start,
            |_| true,
            |id, r| {
                got.push(Hit::new(r.start, r.end, id));
                ControlFlow::Continue(())
            },
        );
        assert_eq!(got, expected, "trial {trial}");
        if let Some(first) = got.first()
            && dfa.first_starts_earliest(first.pattern)
        {
            assert_eq!(
                Some(first),
                expected.iter().min_by_key(|h| (h.start, h.end, h.pattern))
            );
        }
        got.clear();
        let _: ControlFlow<()> = compact.occurrences(
            &bytes[..end],
            start,
            |_| true,
            |id, r| {
                got.push(Hit::new(r.start, r.end, id));
                ControlFlow::Continue(())
            },
        );
        assert_eq!(got, expected, "compact trial {trial}");
        assert_eq!(
            dfa.earliest(&bytes[..end], start),
            compact.earliest(&bytes[..end], start)
        );
        assert_eq!(
            dfa.earliest(&bytes[..end], start),
            expected
                .into_iter()
                .min_by_key(|h| (h.start, h.end, h.pattern))
        );
    }
}

#[test]
fn earliest_refines_across_lane_boundary_and_replay() {
    let dfa = Dfa::build(&["abcdef", "bc", "q", "r", "s", "t"], false).unwrap();
    let mut bytes = [b'.'; 257];
    let start = 9;
    assert!(dfa.can_split(bytes.len() - start));

    // The second lane owns end 78. Its first output is "bc", but
    // its state still contains the longer prefix starting at 75.
    bytes[75..81].copy_from_slice(b"abcdef");
    let expected = Some(Hit::new(75, 81, 0));
    assert_eq!(dfa.earliest(&bytes, start), expected);

    // Overflow the later lanes' buffer before any result is delivered.
    bytes[197..217].fill(b'r');
    assert_eq!(dfa.earliest(&bytes, start), expected);
}

#[test]
fn inherited_outputs_and_late_failure_rows() {
    for words in [["ab", "b", "bc", "a", "b"], ["aa", "a", "aaa", "aaaa", "a"]] {
        let dfa = Dfa::build(&words, false).unwrap();
        let ac = aho_corasick::AhoCorasick::new(words).unwrap();
        for text in ["abc", "ababcbc", "aaaaaa", "bcaabca", ""] {
            let expected: Vec<_> = ac
                .find_overlapping_iter(text)
                .map(|m| (m.pattern().as_usize(), m.range()))
                .collect();
            let mut got = Vec::new();
            let _: ControlFlow<()> = dfa.occurrences(
                text.as_bytes(),
                0,
                |_| true,
                |id, r| {
                    got.push((id, r));
                    ControlFlow::Continue(())
                },
            );
            assert_eq!(got, expected);
        }
    }
}

#[test]
fn trimmed_and_blocked_tables_preserve_suffix_ties_and_partial_candidates() {
    let words = ["a界x", "ba界x", "aba界x", "a界x", "界界x", "🙂界x"];
    let reference = aho_corasick::AhoCorasick::builder()
        .ascii_case_insensitive(true)
        .build(words)
        .unwrap();
    for budget in [0, usize::MAX] {
        let index = General::with_budget(&words, true, budget).unwrap();
        assert_eq!(&*index.tail, "界x".as_bytes());
        assert_eq!(index.blocks.is_empty(), budget != 0);
        for text in [
            "aba界X🙂界X",
            "A界ba界x",
            "ABA界",
            "界界x",
            "aba界y",
            "界X",
            "ba界xaba界X",
        ] {
            for start in 0..=text.len() {
                let expected: Vec<_> = reference
                    .find_overlapping_iter(&text.as_bytes()[start..])
                    .map(|m| Hit::new(m.start() + start, m.end() + start, m.pattern().as_usize()))
                    .collect();
                let mut got = vec![];
                let _: ControlFlow<()> = index.occurrences(
                    text.as_bytes(),
                    start,
                    |_| true,
                    |id, r| {
                        got.push(Hit::new(r.start, r.end, id));
                        ControlFlow::Continue(())
                    },
                );
                assert_eq!(got, expected);
                assert_eq!(
                    index.find(text.as_bytes(), start),
                    expected.first().copied()
                );
                assert_eq!(
                    index.earliest(text.as_bytes(), start),
                    expected
                        .into_iter()
                        .min_by_key(|h| (h.start, h.end, h.pattern))
                );
            }
        }
    }
}

#[test]
fn direct_budget_charges_actual_prefix_rows_and_folded_columns() {
    // Root, a, ab, ac. With the default column there are four classes.
    let words = ["ac", "a", "ab", "a"];
    let bytes = 4 * 4 * size_of::<u32>();
    for folded in [false, true] {
        assert!(Dfa::with_budget(&words, folded, bytes - 1).is_none());
        let table = Dfa::with_budget(&words, folded, bytes).unwrap();
        assert_eq!(table.rows.len() * size_of::<u32>(), bytes);
        assert_eq!(table.earliest(b"AB", 0).is_some(), folded);
    }
}

#[test]
fn removing_a_common_tail_can_reverse_prefix_order() {
    let words = ["aax", "ax", "bax", "bx"];
    let index = General::build(&words, false).unwrap();
    assert_eq!(&*index.tail, b"x");
    let mut got = Vec::new();
    let _: ControlFlow<()> = index.occurrences(
        b"aax bax bx",
        0,
        |_| true,
        |id, range| {
            got.push((id, range));
            ControlFlow::Continue(())
        },
    );
    assert_eq!(
        got,
        [(0, 0..3), (1, 1..3), (2, 4..7), (1, 5..7), (3, 8..10)]
    );
}

#[test]
fn interior_candidates_preserve_matches_across_scan_boundaries() {
    for (words, noise) in [
        (["a~", "b~", "c~", "d~"], "~~~"),
        (["🙂b", "🙂a", "🙂", "🙂🙂"], "🙃😂🙂x"),
    ] {
        let dfa = Dfa::build(&words, false).unwrap();
        assert!(dfa.rewind > 0);
        let reference = aho_corasick::AhoCorasick::new(words).unwrap();
        let text = format!("{noise}{}{}", ".".repeat(64), words.concat());
        for start in 0..=text.len() {
            let expected: Vec<_> = reference
                .find_overlapping_iter(&text.as_bytes()[start..])
                .map(|m| (m.pattern().as_usize(), start + m.start()..start + m.end()))
                .collect();
            let mut got = Vec::new();
            let _: ControlFlow<()> = dfa.occurrences(
                text.as_bytes(),
                start,
                |_| true,
                |id, range| {
                    got.push((id, range));
                    ControlFlow::Continue(())
                },
            );
            assert_eq!(got, expected, "start {start}");
        }
    }
}

#[test]
fn compact_heads_include_inherited_matches_but_not_duplicate_patterns() {
    let equal = Dfa::build(&["cat", "dog", "cat"], false).unwrap();
    assert!(equal.deeper.is_empty());
    assert_eq!(equal.heads.len(), 2);
    let (state, _) = equal.probe(b"cat").unwrap();
    assert_eq!(equal.outputs(state).collect::<Vec<_>>(), [0, 2]);

    // Each prefix ending in 'a' inherits both copies of the one-byte word.
    let table = Dfa::build(&["a", "xbaaaaz", "a"], false).unwrap();
    assert_eq!(table.heads.len(), 6);
    let mut state = 0;
    for (i, b) in b"xbaaaaz".iter().copied().enumerate() {
        state = table.next_state(state, b);
        let depth = i + 1;
        for (j, rows) in table.deeper.iter().enumerate() {
            assert_eq!(rows.contains(&state), depth > table.min_prefix + 2 * j);
        }
        if b == b'a' {
            assert_eq!(table.outputs(state).collect::<Vec<_>>(), [0, 2]);
        }
    }
    assert_eq!(table.longest(state), 1);
}

#[test]
fn earlier_start_can_win_after_more_than_u16_prefix_steps() {
    // The first accepting state inherits bc! and c!. Refinement must
    // traverse the nonmatching middle even when the shared tail is trimmed.
    let long = format!("abc!{}!", "d".repeat(1 << 16));
    let words = ["bc!", &long, "c!", "bc!", &long];
    let direct = Dfa::build(&words, false).unwrap();
    let blocked = General::with_budget(&words, false, 0).unwrap();
    assert_eq!(&*blocked.tail, b"!");
    assert_eq!(blocked.min_pattern_len(), 2);
    assert_eq!(blocked.max_pattern_len(), long.len());
    let text = format!("~{long}~");
    for bytes in [text.as_bytes(), &text.as_bytes()[..text.len() - 2]] {
        let expected = if bytes.len() == text.len() {
            Hit::new(1, 1 + long.len(), 1)
        } else {
            Hit::new(2, 5, 0)
        };
        assert_eq!(direct.earliest(bytes, 0), Some(expected));
        assert_eq!(blocked.earliest(bytes, 0), Some(expected));
    }
}

#[test]
fn paired_depth_intervals_bound_long_inherited_chains() {
    for n in [1024, 1025] {
        let word = "a".repeat(n);
        let table = Dfa::build(&["a", &word], false).unwrap();
        assert_eq!(table.heads.len(), n);
        assert_eq!(table.deeper.len(), n / 2);
        assert_eq!(table.max_pattern_len(), n);
        assert_eq!(table.earliest(word.as_bytes(), 0), Some(Hit::new(0, 1, 0)));
    }
}

#[test]
fn unpadded_rows_decode_reverse_indices_up_to_the_state_limit() {
    let words = ["a", "ab", "b"];
    let table = Dfa::build(&words, false).unwrap();
    assert_eq!(table.rows.len(), 4 * 3);
    let ab = table.next_state(table.next_state(0, b'a'), b'b');
    assert_eq!(table.outputs(ab).collect::<Vec<_>>(), [1, 2]);

    // Exercise the end of the address space without allocating a large table.
    for width in 1..=256 {
        let scale = u32::MAX / width;
        let count = scale as usize;
        let width = width as usize;
        let size = count * width;
        for k in [1, 2, 3, count / 2, count - 1, count] {
            assert_eq!(head_index(size, size - k * width, scale), k - 1);
        }
    }
}

#[test]
#[should_panic]
fn external_state_must_leave_room_for_every_column() {
    let dfa = Dfa::build(&["a", "b"], false).unwrap();
    dfa.next_state(dfa.last_row + 1, b'a');
}

#[test]
fn inherited_heads_mark_original_ids_and_allow_conservative_collisions() {
    // A nonterminal abc reports bc before its suffix c. The prefix zabc
    // inherits the same chain through the nonterminal failure row abc.
    let words = ["c", "abcd", "bc", "zabcq", "x"];
    let dfa = Dfa::build(&words, false).unwrap();
    for prefix in ["abc", "zabc"] {
        let state = prefix.bytes().fold(0, |state, b| dfa.next_state(state, b));
        assert_eq!(dfa.outputs(state).collect::<Vec<_>>(), [2, 0]);
    }
    assert!(!dfa.first_starts_earliest(2));
    assert!(dfa.first_starts_earliest(0));
    assert!(dfa.first_starts_earliest(1));

    // A terminal abc, by contrast, leads its own output chain.
    let dfa = Dfa::build(&["c", "abc", "bc"], false).unwrap();
    let (state, _) = dfa.probe(b"abc").unwrap();
    assert_eq!(dfa.outputs(state).collect::<Vec<_>>(), [1, 2, 0]);
    assert!(dfa.first_starts_earliest(1));
    assert!(dfa.first_starts_earliest(2));

    let extra: Vec<_> = (0..64).map(|i| format!("q{i:02}")).collect();
    let mut words = vec!["bc", "abcd"];
    words.extend(extra.iter().map(String::as_str));
    let dfa = Dfa::build(&words, false).unwrap();
    assert!(!dfa.first_starts_earliest(0));
    assert!(!dfa.first_starts_earliest(64));
    assert!(dfa.first_starts_earliest(65));
}

#[test]
fn frequent_candidates_keep_order_and_crossing_matches() {
    for (words, noise, rewind) in [
        (["ax", "aax", "aa", "aaxa"], "a_", 0),
        (["áx", "ááx", "áá", "ááxá"], "á_", 1),
    ] {
        let dfa = Dfa::build(&words, false).unwrap();
        assert!(dfa.filtered());
        assert_eq!(dfa.rewind, rewind);
        let reference = aho_corasick::AhoCorasick::new(words).unwrap();
        // Slide the first real hit through the probes and lane cuts.
        // The dense tail forces ordered replay with overlapping suffixes.
        let start = 7;
        for before in 0..=192 {
            let mut text = ".".repeat(start);
            text.push_str(&noise.repeat(before));
            text.push_str(words[3]);
            text.push_str(&noise.repeat(192 - before));
            text.push_str(&words[1].repeat(24));
            let bytes = text.as_bytes();
            let expected: Vec<_> = reference
                .find_overlapping_iter(&bytes[start..])
                .map(|m| Hit::new(start + m.start(), start + m.end(), m.pattern().as_usize()))
                .collect();
            let mut hits = Vec::new();
            let _: ControlFlow<()> = dfa.occurrences(
                bytes,
                start,
                |_| true,
                |id, span| {
                    hits.push(Hit::new(span.start, span.end, id));
                    ControlFlow::Continue(())
                },
            );
            assert_eq!(hits, expected);
            assert_eq!(dfa.find(bytes, start), expected.first().copied());
            assert_eq!(
                dfa.earliest(bytes, start),
                expected
                    .into_iter()
                    .min_by_key(|h| (h.start, h.end, h.pattern))
            );
        }
    }
}
