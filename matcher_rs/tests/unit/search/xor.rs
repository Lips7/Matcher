use super::*;

fn compare<const SCALAR: bool>(words: &[&str], text: &str, expected: &[Hit]) {
    let mut trie = Trie::<SCALAR>::build(words).unwrap();
    verify(&trie, text, expected);
    if trie.dense.take().is_some() {
        verify(&trie, text, expected);
    }
}

fn verify<const SCALAR: bool>(trie: &Trie<SCALAR>, text: &str, expected: &[Hit]) {
    let mut got = Vec::new();
    let _: ControlFlow<()> = trie.occurrences(text, |id, r| {
        got.push(Hit::new(r.start, r.end, id));
        ControlFlow::Continue(())
    });
    assert_eq!(got, expected);
    assert_eq!(trie.first(text), expected.first().map(|h| h.pattern));
    assert_eq!(
        trie.earliest(text),
        expected
            .iter()
            .min_by_key(|h| (h.start, h.end, h.pattern))
            .copied()
    );
}

#[test]
fn scalar_and_byte_arrays_preserve_every_output() {
    let mut seed = 0x45773255_u32;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let chars = [
        'a', 'b', 'c', '中', '国', 'é', '\0', '\u{ffff}', 'あ', '\u{301}',
    ];
    for trial in 0..512 {
        let width = 1 + trial % chars.len();
        let mut generate = |n| (0..n).map(|_| chars[draw(width)]).collect::<String>();
        let owned: Vec<_> = (0..2 + trial % 73).map(|i| generate(1 + i % 9)).collect();
        let words: Vec<_> = owned.iter().map(String::as_str).collect();
        let text = format!("🙂{}𠀀{}{}", generate(50), words.join(""), generate(18));
        let ac = aho_corasick::AhoCorasick::new(&words).unwrap();
        let expected: Vec<_> = ac
            .find_overlapping_iter(&text)
            .map(|m| Hit::new(m.start(), m.end(), m.pattern().as_usize()))
            .collect();
        compare::<true>(&words, &text, &expected);
        compare::<false>(&words, &text, &expected);
    }
}

#[test]
fn supplementary_symbols_fall_back_to_bytes() {
    let words = ["🙂", "🙂中", "中", "中🙂", "𠀀🙂"];
    assert!(Trie::<true>::build(&words).is_none());
    let text = "🙂中🙂𠀀🙂";
    let ac = aho_corasick::AhoCorasick::new(words).unwrap();
    let expected: Vec<_> = ac
        .find_overlapping_iter(text)
        .map(|m| Hit::new(m.start(), m.end(), m.pattern().as_usize()))
        .collect();
    compare::<false>(&words, text, &expected);
}

#[test]
fn long_narrow_frontiers_preserve_branching_and_failure_outputs() {
    // A long shared path, then a wide fanout. Its failure chain refers
    // to short rows that left the placement queue thousands of steps ago.
    let prefix = "中a".repeat(1024);
    let mut owned: Vec<_> = (0..128)
        .map(|i| format!("{prefix}{}xy", char::from_u32(0x5000 + i).unwrap()))
        .collect();
    owned.extend(["xy", "y", "xy", "xya"].map(str::to_owned));
    let words: Vec<_> = owned.iter().map(String::as_str).collect();
    let text = format!("{}a{}{}", words[127], words[1], words[73]);
    let expected: Vec<_> = aho_corasick::AhoCorasick::new(&words)
        .unwrap()
        .find_overlapping_iter(&text)
        .map(|m| Hit::new(m.start(), m.end(), m.pattern().as_usize()))
        .collect();
    compare::<true>(&words, &text, &expected);
    compare::<false>(&words, &text, &expected);
}

#[test]
fn scalar_rows_preserve_fallback_chains_and_suffix_outputs() {
    // The leaf abc inherits the outgoing edges of bc. Its suffixes bc
    // and c are also terminals in this dictionary. The longer live
    // prefix starting at a may still win after the early hit on b.
    let words = [
        "abc", "bc", "b", "c", "bcde", "cd", "bc", "π猫", "猫", "猫é",
    ];
    let trie = Trie::<true>::build(&words).unwrap();
    assert!(trie.dense.is_some());
    assert!(Trie::<false>::build(&words).unwrap().dense.is_none());
    let ac = aho_corasick::AhoCorasick::new(words).unwrap();
    for text in ["abcdeπ猫é", "abcabcde", "🐕π猫猫éabc", "abbbcd", "bπ猫🐕é"] {
        let expected: Vec<_> = ac
            .find_overlapping_iter(text)
            .map(|m| Hit::new(m.start(), m.end(), m.pattern().as_usize()))
            .collect();
        compare::<true>(&words, text, &expected);
    }
}

#[test]
fn scalar_rows_budget_counts_distinct_internal_prefixes() {
    let keys: Vec<_> = (0..1024)
        .map(|i| char::from_u32(0x4e00 + i).unwrap().to_string())
        .collect();
    let singles: Vec<_> = keys.iter().map(String::as_str).collect();
    let trie = Trie::<true>::build(&singles).unwrap();
    // All leaves can point back to row zero.
    assert_eq!(trie.dense.unwrap().cells.len(), 1 + keys.len());
    let longer: Vec<_> = keys.iter().map(|s| format!("{s}{s}")).collect();
    let pairs: Vec<_> = longer.iter().map(String::as_str).collect();
    let trie = Trie::<true>::build(&pairs).unwrap();
    assert!(trie.dense.is_none());
    assert_eq!(trie.first(&longer[735]), Some(735));
}

#[test]
fn only_a_direct_scalar_output_settles_the_leftmost_start() {
    let trie = Trie::<true>::build(&["猫", "é猫x", "猫犬", "é猫xy"]).unwrap();
    let first = |text: &str| {
        trie.walk(text, |prefix, output, _| {
            assert_eq!(output, 0);
            ControlFlow::Break(prefix)
        })
        .break_value()
        .unwrap()
    };
    // Same first output. Its longest live prefix differs by two bytes.
    assert!(matches!(first("猫犬"), Prefix::Terminal(3)));
    assert!(matches!(first("é猫x"), Prefix::Live(_)));
    assert_eq!(trie.earliest("猫犬"), Some(Hit::new(0, 3, 0)));
    assert_eq!(trie.earliest("é猫xy"), Some(Hit::new(0, 6, 1)));
    assert_eq!(trie.earliest("é猫犬"), Some(Hit::new(2, 5, 0)));
    assert_eq!(trie.earliest("🐕é猫x"), Some(Hit::new(4, 10, 1)));
}

#[test]
fn absent_scalars_reset_live_and_report_rows_before_projection() {
    let words = ["abc", "bcd", "c", "i"];
    // ! breaks ab, the emoji breaks the bc suffix of abc, and both
    // letters of the expansion ß -> ss are outside the alphabet.
    let prefix = "Ab!cAbc🙂dAßbc";
    let expected = [
        Hit::new(3, 4, 2),
        Hit::new(4, 7, 0),
        Hit::new(6, 7, 2),
        Hit::new(16, 17, 2),
    ];
    compare::<true>(&words, &prefix.to_ascii_lowercase(), &expected);

    let ordinary = super::super::Index::build(&words, false).unwrap();
    let check = |index: &Normalized| {
        let cut = ControlFlow::Continue(Some(prefix.len()));
        for (tail, stop, count) in [
            ("", ControlFlow::Continue(None), 4),
            ("Ａbc", cut, 4),
            ("𝕒bc", cut, 4),
            ("ﬃabc", cut, 4),
            // Break at abc, before the tied suffix c and the later barrier.
            ("Ａbc", ControlFlow::Break(7), 2),
        ] {
            let mut seen = Vec::new();
            let result = index.scan(&ordinary, &format!("{prefix}{tail}"), |id, r| {
                seen.push(Hit::new(r.start, r.end, id));
                if stop.is_break() && id == 0 {
                    return ControlFlow::Break(r.end);
                }
                ControlFlow::Continue(())
            });
            assert_eq!(seen, expected[..count]);
            assert_eq!(result, stop);
        }
    };
    let mut index = Normalized::build(&words).unwrap();
    check(&index);
    let Normalized::Remapped(trie) = &mut *index else {
        unreachable!()
    };
    assert!(trie.dense.take().is_some());
    check(&index);
}

#[test]
fn stable_sparse_scan_owns_prefix_hits_before_each_kind_of_cut() {
    use crate::{Matcher, Transform as P, search::Index};
    let mut builder = Matcher::builder()
        .add_expression(1, P::NONE, "ж{2,}")
        .add_expression(2, P::NORMALIZE, "ж{2,}")
        .add_expression(3, P::NORMALIZE, "жж{2,}~я")
        .add_expression(4, P::NORMALIZE, "会|社{2,}")
        .add_expression(5, P::NORMALIZE, "α{2,}");
    // Each distinct pair needs a separate internal row. Even before
    // the five rules above, 769 rows x 769 columns exceed 2 MiB.
    for n in 0..768 {
        let c = char::from_u32(0x5000 + n).unwrap();
        builder = builder.add_expression(100 + n, P::NONE, format!("{c}{c}"));
    }
    let matcher = builder.build().unwrap();
    let group = matcher.general().joint_fold().unwrap();
    let Index::Charwise(scalar) = &group.index else {
        panic!("expected a scalar trie")
    };
    assert!(scalar.index.dense.is_none());
    let normalized = group.normalized.as_deref().unwrap();
    assert!(matches!(normalized, Normalized::Stable(_)));

    // The irrelevant width change and supplementary gap precede the
    // retained overlap. Expected spans below are local source bytes.
    let head = "Ŀ🙂".repeat(12);
    for (prefix, tail, want) in [
        ("ж", "Я", &[][..]),
        ("ж", "Ж", &[(2u32, 0usize, 4usize)]),
        ("жж", "Ж", &[(1, 0, 4), (2, 0, 4), (3, 0, 6)]),
        ("жж", "ЖЯ", &[(1, 0, 4), (2, 0, 4)]),
        ("ж", "㍿", &[(4, 2, 5)]),
        ("α", "𝛂", &[(5, 0, 6)]),
    ] {
        let text = format!("{head}{prefix}{tail}");
        let cut = head.len() + prefix.len();
        let mut hits = 0;
        let stop = normalized.scan::<()>(&group.index, &text, |_, span| {
            assert!(span.start >= head.len() && span.end <= cut);
            hits += 1;
            ControlFlow::Continue(())
        });
        assert_eq!(stop, ControlFlow::Continue(Some(cut)));
        // жж delivers two singletons and their overlapping pair.
        assert_eq!(hits, if prefix == "жж" { 3 } else { 1 });

        let mut actual = matcher.find_all(&text);
        actual.sort_by_key(|hit| hit.id);
        assert!(
            actual
                .iter()
                .map(|h| (h.id, h.start - head.len(), h.end - head.len()))
                .eq(want.iter().copied()),
            "{prefix}{tail} {actual:?}"
        );
        let mut ids = matcher.match_ids(&text);
        ids.sort_unstable();
        assert!(ids.into_iter().eq(want.iter().map(|t| t.0)));
        assert_eq!(matcher.is_match(&text), !want.is_empty());
        assert_eq!(
            matcher.find(&text),
            actual.into_iter().min_by_key(|h| (h.start, h.end, h.id))
        );
    }
}

#[test]
fn scalar_reports_end_after_the_hit_and_projection_starts_before_the_edit() {
    let words = ["é猫", "猫", "s"];
    let expected = [Hit::new(4, 9, 0), Hit::new(6, 9, 1), Hit::new(9, 10, 2)];
    compare::<true>(&words, "🙂é猫s", &expected);

    let ordinary = super::super::Index::build(&words, false).unwrap();
    let check = |index: &Normalized| {
        // É → é preserves width. Each form of s below requires projection.
        for (prefix, hits) in [("", &expected[..0]), ("🙂É猫s", &expected[..])] {
            // Distinguish exhaustion after a final hit from a barrier
            // on the last scalar, including when there is no prior hit.
            for tail in ["", "ß", "ｓ", "𝕤", "ßé猫", "ｓé猫", "𝕤é猫"] {
                let mut seen = Vec::new();
                let result = index.scan::<()>(&ordinary, &format!("{prefix}{tail}"), |id, span| {
                    seen.push(Hit::new(span.start, span.end, id));
                    ControlFlow::Continue(())
                });
                let cut = (!tail.is_empty()).then_some(prefix.len());
                assert_eq!(result, ControlFlow::Continue(cut));
                assert_eq!(seen, hits);
            }
        }
    };
    let mut index = Normalized::build(&words).unwrap();
    check(&index);
    let Normalized::Remapped(trie) = &mut *index else {
        unreachable!()
    };
    assert!(trie.dense.take().is_some());
    check(&index);
}
