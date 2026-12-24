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
        let _: ControlFlow<()> = dfa.occurrences(&bytes[..end], start, |id, r| {
            got.push(Hit::new(r.start, r.end, id));
            ControlFlow::Continue(())
        });
        assert_eq!(got, expected, "trial {trial}");
        assert_eq!(
            dfa.earliest(&bytes[..end], start),
            expected
                .into_iter()
                .min_by_key(|h| (h.start, h.end, h.pattern))
        );
    }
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
            let _: ControlFlow<()> = dfa.occurrences(text.as_bytes(), 0, |id, r| {
                got.push((id, r));
                ControlFlow::Continue(())
            });
            assert_eq!(got, expected);
        }
    }
}
