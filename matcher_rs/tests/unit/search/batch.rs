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
    batch.scan::<true>(&docs, |_, id, dfa, state, _| {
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
    batch.scan::<false>(&docs, |_, id, _, _, _| {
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
    let words = ["abcdef", "猫犬"];
    let reference = DFA::builder().prefilter(false).build(words).unwrap();
    let dfa = Dfa::build(&words, false).unwrap();
    let batch = BatchDfa {
        dfa: &dfa,
        skip_ascii: false,
    };
    // Two short rows finish after four bytes, possibly in the middle of
    // the first pattern or a UTF-8 scalar in either remaining lane.
    let miss = ".".repeat(8200);
    for gap in [0, 1, 3, 4, 512, 4095] {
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
            batch.scan::<false>(&docs, |_, row, dfa, state, end| {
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
