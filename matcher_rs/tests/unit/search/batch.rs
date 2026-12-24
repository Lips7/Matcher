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
