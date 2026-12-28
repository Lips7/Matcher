
#[test]
fn filtered_prefix_can_finish_or_resume_at_any_hit() {
    // Cover both continuations with the DFA partway through a literal.
    // A long literal exercises overlap wider than the initial probe.
    for (parts, filler) in [
        (["a", "aa", "aaaaaaaaaaaaaaaaaaax"], "a"),
        (["á", "áá", "áááááááááx"], "á"),
    ] {
        let dfa = Dfa::build(&parts, false).unwrap();
        let reference = aho_corasick::AhoCorasick::new(parts).unwrap();
        for dense in [false, true] {
            let tail = if dense { filler } else { "." }.repeat(256);
            for padding in 0..=5 {
                let text = format!("...{}{}{}{}", ".".repeat(padding), parts[2], tail, parts[2]);
                let start = 3;
                let bytes = text.as_bytes();
                assert!(dfa.candidate(&bytes[start..start + 8]).is_some());
                assert_eq!(dfa.common_candidates(&bytes[start..]), dense);
                let expected: Vec<_> = reference
                    .find_overlapping_iter(&bytes[start..])
                    .map(|m| (m.pattern().as_usize(), start + m.start()..start + m.end()))
                    .collect();
                for limit in [1, 3, 12, 28, expected.len(), usize::MAX] {
                    let mut actual = Vec::new();
                    let result = dfa.occurrences(
                        bytes,
                        start,
                        |_| true,
                        |id, span| {
                            actual.push((id, span));
                            if actual.len() == limit {
                                return ControlFlow::Break(());
                            }
                            ControlFlow::Continue(())
                        },
                    );
                    assert_eq!(result.is_break(), expected.len() >= limit);
                    assert_eq!(actual, expected[..limit.min(expected.len())]);
                }
            }
        }
    }
}
