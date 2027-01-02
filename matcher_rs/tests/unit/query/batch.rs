use crate::{Matcher, Transform};

#[test]
fn non_ascii_starts_skip_only_the_prefix_of_each_document() {
    let words = [
        "中文", "国", "天气", "音乐", "播放", "查询", "提醒", "日历", "一", "地", "花", "电", "问",
        "火", "金", "水",
    ];
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, w)| {
            b.add_expression(i as u32, Transform::NONE, *w)
        })
        .build()
        .unwrap();
    assert!(
        matcher
            .compiled
            .plain_rules()
            .unwrap()
            .batch_dfa()
            .is_some()
    );
    let late = format!("{}中文", "x".repeat(8192));
    let mixed = format!("{}播放音乐", "x".repeat(129));
    let docs = [
        "", "abc", "中", "文", "天气", &mixed, "音乐", &late, "abc火", "电", "x",
    ];
    assert_eq!(
        matcher.batch_is_match(&docs),
        docs.map(|s| matcher.is_match(s))
    );
    assert_eq!(
        matcher.batch_find_any(&docs),
        docs.map(|s| matcher.find_any(s))
    );
    assert_eq!(matcher.batch_find(&docs), docs.map(|s| matcher.find(s)));
    assert_eq!(
        matcher.batch_find_all(&docs),
        docs.map(|s| matcher.find_all(s))
    );
    assert_eq!(
        matcher.batch_match_ids(&docs),
        docs.map(|s| matcher.match_ids(s))
    );
}

#[test]
fn find_preserves_native_first_match_and_fallback() {
    let mut words: Vec<String> = ["a", "ab", "b", "abc", "bc", "中abc", "中"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    words.extend((0..128).map(|i| format!("word{i:03}")));
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_expression(10 + (i as u32) * 7, Transform::NONE, word)
        })
        .build()
        .unwrap();
    assert!(
        matcher
            .compiled
            .plain_rules()
            .unwrap()
            .batch_dfa()
            .is_some()
    );
    let docs = [
        "abc", "中abc", "", "word127", "no match", "babc", "ab", "abcabc", "中", "word000",
    ];
    for n in [0, 1, 7, 8, docs.len()] {
        let expected: Vec<_> = docs[..n].iter().map(|doc| matcher.find_any(doc)).collect();
        assert_eq!(matcher.batch_find_any(&docs[..n]), expected);
    }
    let general = Matcher::builder()
        .add_expression(123, Transform::NORMALIZE, "abc")
        .build()
        .unwrap();
    let expected: Vec<_> = docs.iter().map(|doc| general.find_any(doc)).collect();
    assert_eq!(general.batch_find_any(&docs), expected);
}

#[test]
fn batch_find_resolves_earlier_starts_and_shorter_ties_across_refills() {
    let words = [
        "b", "abcd", "pbcdef", "cd", "xy", "xyz", "yz", "猫犬", "犬", "q", "r", "s", "t", "u", "v",
    ];
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_literal(100 - i as u32, Transform::NONE, *word)
        })
        .build()
        .unwrap();
    assert!(
        matcher
            .compiled
            .plain_rules()
            .unwrap()
            .batch_dfa()
            .is_some()
    );
    let late = format!("{}abcd", ".".repeat(4092));
    let mut sparse = ["abcd", "", &late, "xyz", &late, &late, "猫犬", &late];
    for (replacement, full) in [("", false), ("b", true)] {
        sparse[1] = replacement;
        assert_eq!(
            super::eligible::<4>(&sparse, &matcher.compiled).is_some(),
            full
        );
        assert_eq!(matcher.batch_find(&sparse), sparse.map(|s| matcher.find(s)));
    }
    let docs = [
        "abcd", "xyz", "", "犬", "猫犬", "...abcd", "abc", "pbcdef", &late, "..xyz", "abcd", "猫犬",
    ];
    for n in [7, 8, 9, docs.len()] {
        let expected: Vec<_> = docs[..n].iter().map(|doc| matcher.find(doc)).collect();
        assert_eq!(matcher.batch_find(&docs[..n]), expected);
    }
}

#[test]
fn a_cluster_of_early_hits_at_either_end_keeps_the_batch_scan() {
    let matcher = [
        "abcd", "efgh", "ijkl", "mnop", "qrst", "uvwx", "yzab", "cdef",
    ]
    .iter()
    .enumerate()
    .fold(Matcher::builder(), |b, (i, word)| {
        b.add_literal(i as u32, Transform::NONE, *word)
    })
    .build()
    .unwrap();
    let rules = matcher.compiled.plain_rules().unwrap();
    let sparse = format!("{}abcd", ".".repeat(320));
    let dense = "abcd".repeat(81);
    let check = |docs: &[&str]| {
        let mut ids = matcher.batch_match_ids(docs);
        let mut hits = matcher.batch_find_all(docs);
        for (i, doc) in docs.iter().enumerate() {
            let mut expected = matcher.find_all(doc);
            expected.sort_unstable_by_key(|v| v.id);
            hits[i].sort_unstable_by_key(|v| v.id);
            ids[i].sort_unstable();
            assert_eq!(hits[i], expected);
            assert!(ids[i].iter().copied().eq(expected.iter().map(|v| v.id)));
        }
    };
    let late = [sparse.as_str(); 16];
    assert!(rules.exhaustive_batch_dfa(&late[..8]).is_some());
    // The small nibble filter rejects every complete vector of dots.
    assert_eq!(
        rules.exhaustive_batch_dfa(&late).is_none(),
        matches!(rules.scan, crate::compiler::PlainIndex::Small(_))
    );
    for (start, end) in [(0, 8), (8, 16)] {
        let mut docs = late;
        docs[start..end].fill(dense.as_str());
        assert!(rules.exhaustive_batch_dfa(&docs).is_some());
        check(&docs);
    }
    check(&late);
    // Clear prefixes and sparse rows at the edges can mask dense regions.
    let false_alarms = format!("{}{}", ".".repeat(192), "abc#".repeat(144));
    let mut masked = [false_alarms.as_str(); 64];
    masked[..2].fill(sparse.as_str());
    masked[62..].fill(sparse.as_str());
    assert!(rules.exhaustive_batch_dfa(&masked).is_some());
    check(&masked);
    let short = ["abcd"; 16];
    assert!(rules.exhaustive_batch_dfa(&short).is_some());
}

#[test]
fn interleaved_prefix_and_vector_suffix_share_every_crossing_start() {
    for count in [8, 32] {
        let mut words = vec![
            "x猫yz".to_owned(),
            "xyz".to_owned(),
            "a".repeat(16),
            "b".repeat(17),
            "q".repeat(64),
        ];
        words.extend((words.len()..count).map(|i| format!("{}mark{i}", (b'A' + i as u8) as char)));
        let m = words
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (i, w)| {
                b.add_literal(i as u32, Transform::NONE, w.as_str())
            })
            .build()
            .unwrap();
        let rules = m.compiled.plain_rules().unwrap();
        assert!(rules.batch_dfa().is_some());
        for n in [17, 55, 127, 128, 129, 192, 257, 4096] {
            let fill = "#".repeat(n);
            for word in &words[..5] {
                for offset in (0..=17).chain(n - 8..=n) {
                    let hit = format!("{}{}{}", &fill[..offset], word, &fill[offset..]);
                    let docs = [
                        hit.as_str(),
                        "!",
                        "x猫yz",
                        "",
                        &fill,
                        &hit,
                        &fill,
                        &hit,
                        &hit,
                        "x猫",
                        &fill,
                    ];
                    let expected =
                        docs.map(|d| words.iter().position(|w| d.contains(w)).map(|i| i as u32));
                    assert_eq!(m.batch_is_match(&docs), expected.map(|id| id.is_some()));
                    assert_eq!(m.batch_find_any(&docs), expected);
                }
            }
        }
    }
}

#[test]
fn suffix_begins_inside_a_scalar_before_a_crossing_hit() {
    let words = [
        "x猫yz", "tiger", "uvwx", "apple", "dove", "pink", "happy", "space",
    ];
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (id, w)| {
            b.add_literal(id as u32, Transform::NONE, *w)
        })
        .build()
        .unwrap();
    let rules = matcher.compiled.plain_rules().unwrap();
    assert!(rules.batch_dfa().is_some());
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("ssse3") {
        assert!(rules.vectorized());
    }

    // The longest literal is six bytes. Byte 11 lies inside the first
    // scalar, so the suffix must start at byte 13. Byte 16 lies inside
    // the second scalar in the matching rows.
    let padding = "#".repeat(224);
    let yes = format!("##########猫x猫yz{padding}");
    let no = format!("##########猫x猫yy{padding}");
    let docs = [yes.as_str(), &no, &no, &yes, "x猫yz", &yes, &no, &no, &yes];
    let expected = docs.map(|s| s.contains(words[0]));
    assert_eq!(matcher.batch_is_match(&docs), expected);
    assert_eq!(
        matcher.batch_find_any(&docs),
        expected.map(|v| v.then_some(0))
    );
}

#[test]
fn pair_windows_choose_rows_only_for_vector_sized_sparse_samples() {
    let words = [
        "amber", "badge", "chair", "dream", "elmwood", "frost", "grape", "honey", "ivory", "jewel",
        "kites", "lemon", "mouse", "night", "olive", "pearl", "queen", "river", "stone", "tulip",
        "under", "violet", "wheat", "xenon", "yacht", "zebra", "light", "cedar", "raven", "flame",
        "poppy", "maple",
    ];
    let m = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_literal(i as u32, Transform::NONE, *word)
        })
        .build()
        .unwrap();
    let rules = m.compiled.plain_rules().unwrap();
    assert!(rules.batch_dfa().is_some());
    let late = format!("{}zebra", ".".repeat(192));
    let early = format!("amber{late}");
    let boundary = format!("{}猫lemon", ".".repeat(31));
    let mut docs: [&str; 8] = [
        &early,
        &late,
        &late,
        "",
        &late,
        &late,
        &boundary,
        "amberamber",
    ];
    let mut ids = vec![vec![999]; 12];
    let mut hits = Vec::new();
    for (probe, clear) in [
        (late.as_str(), true),
        (early.as_str(), false),
        ("", false),
        ("short", false),
    ] {
        for i in [2, 5] {
            docs[2] = &late;
            docs[5] = &late;
            docs[i] = probe;
            let compiled = &m.compiled;
            let by_row = clear && rules.vectorized();
            assert_eq!(super::eligible::<0>(&docs, compiled).is_none(), by_row);
            assert_eq!(super::eligible::<1>(&docs, compiled).is_none(), by_row);
            assert_eq!(super::eligible::<4>(&docs, compiled).is_none(), by_row);
            assert_eq!(m.batch_is_match(&docs), docs.map(|d| m.is_match(d)));
            assert_eq!(m.batch_find(&docs), docs.map(|d| m.find(d)));
            let witnesses = m.batch_find_any(&docs);
            m.batch_match_ids_into(&docs, &mut ids);
            m.batch_find_all_into(&docs, &mut hits);
            assert_eq!((ids.len(), hits.len()), (docs.len(), docs.len()));
            for (j, d) in docs.iter().enumerate() {
                let mut expected = m.find_all(d);
                expected.sort_unstable_by_key(|hit| hit.id);
                hits[j].sort_unstable_by_key(|hit| hit.id);
                ids[j].sort_unstable();
                assert_eq!(hits[j], expected);
                assert!(ids[j].iter().copied().eq(expected.iter().map(|hit| hit.id)));
                assert_eq!(witnesses[j].is_some(), !ids[j].is_empty());
                if let Some(id) = witnesses[j] {
                    assert!(ids[j].contains(&id));
                }
            }
        }
    }
}

#[test]
fn batch_proofs_respect_document_local_counts_guards_and_vetoes() {
    let dense = format!("{} stop", "a".repeat(64));
    let long = format!("{} cat", "x".repeat(crate::search::MIN_EVIDENCE_BYTES));
    let sample = [
        "",
        "cat",
        "ca",
        "t",
        "a",
        "a",
        "AaA",
        "cat cat",
        "cAt CAT",
        "bob dog",
        "bob dog stop",
        "egg",
        "SS",
        "ß",
        "dog",
        "SS cat x",
        "猫cat",
        "CAT㍿",
        &dense,
        &long,
    ];
    let docs: Vec<_> = sample.into_iter().cycle().take(131).collect();
    for (raw, folded, word) in [
        (Transform::NONE, Transform::NONE, "cat"),
        (Transform::NORMALIZE, Transform::NORMALIZE, "cat"),
        (Transform::NONE, Transform::NORMALIZE, "cat"),
        (Transform::NONE, Transform::NORMALIZE, "CAT"),
    ] {
        let matcher = Matcher::builder()
            .add_expression(31, raw, word)
            .add_expression(12, raw, r"\bcat\b")
            .add_expression(9, folded, "at|cat{2,3}")
            .add_expression(10, raw, "bob&dog~stop")
            .add_expression(5, folded, r"\bcat\b~x")
            .add_expression(16, raw, "a{2,}~stop")
            .add_expression(1, folded, "ss|egg")
            .add_expression(17, folded, "dog{1,2}")
            .build()
            .unwrap();
        assert!(matcher.general().proof_rows::<true>(&docs).is_some());
        let mut hits = matcher.batch_find_all(&docs);
        let mut ids = matcher.batch_match_ids(&docs);
        for rows in [&docs[..], &docs[..8], &docs[..65], &docs[..7]] {
            matcher.batch_find_all_into(rows, &mut hits);
            matcher.batch_match_ids_into(rows, &mut ids);
            assert_eq!(hits.len(), rows.len());
            assert_eq!(ids.len(), rows.len());
            let first = matcher.batch_find(rows);
            for (i, &text) in rows.iter().enumerate() {
                let mut expected = matcher.find_all(text);
                expected.sort_unstable_by_key(|h| h.id);
                hits[i].sort_unstable_by_key(|h| h.id);
                ids[i].sort_unstable();
                assert_eq!(hits[i], expected, "{text:?}");
                assert!(ids[i].iter().copied().eq(expected.iter().map(|h| h.id)));
                assert_eq!(first[i], matcher.find(text));
            }
        }
    }
}

#[test]
fn batch_proofs_preserve_early_direct_hits() {
    let m = ["abc", "x", "y", "z", "q", "r", "abc{2,}"]
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, expr)| {
            b.add_expression(i as u32, Transform::NONE, *expr)
        })
        .build()
        .unwrap();
    let docs = ["abc"; 16];
    assert!(m.general().direct_majority().is_some());
    assert!(m.general().proof_rows::<true>(&docs).is_none());
    assert_eq!(m.batch_find(&docs), docs.map(|doc| m.find(doc)));
}

#[test]
fn saved_batch_state_preserves_crossing_terms_and_counts() {
    let m = [
        "x{24}", "xx{23}", "xyz&yz", "yz~stop", "a&b", "c&d", "q&v", "j|s",
    ]
    .into_iter()
    .enumerate()
    .fold(Matcher::builder(), |b, (i, expr)| {
        b.add_expression(i as u32, Transform::NONE, expr)
    })
    .build()
    .unwrap();
    // The 24th accepting state also has a suffix. The next match
    // needs its trailing x. An extra x must veto both exact counts.
    let samples: Vec<_> = [23, 24, 25, 127]
        .into_iter()
        .flat_map(|n| ["", "yz", "yz stop", "yz 🦊"].map(|s| format!("{}{s}", "x".repeat(n))))
        .collect();
    let docs: Vec<_> = samples
        .iter()
        .map(String::as_str)
        .cycle()
        .take(131)
        .collect();
    assert!(m.general().proof_rows::<true>(&docs).is_some());
    let all = m.batch_find_all(&docs);
    let ids = m.batch_match_ids(&docs);
    let first = m.batch_find(&docs);
    for (i, text) in docs.iter().enumerate() {
        let mut actual = all[i].clone();
        let mut expected = m.find_all(text);
        actual.sort_unstable_by_key(|h| h.id);
        expected.sort_unstable_by_key(|h| h.id);
        assert_eq!(actual, expected, "{text}");
        let mut row = ids[i].clone();
        row.sort_unstable();
        assert!(row.iter().copied().eq(expected.iter().map(|h| h.id)));
        assert_eq!(first[i], m.find(text));
    }
}

#[test]
fn joined_proofs_keep_ascii_negatives_local_to_the_document() {
    let m = Matcher::builder()
        .add_expression(4, Transform::NONE, "a|b&猫e")
        .add_expression(2, Transform::NORMALIZE, "c|d&犬f")
        .build()
        .unwrap();
    let docs = [
        "a", "b", "cc", "abc", "cd", "d犬F", "a猫e", "A猫e", "C犬f", "x",
    ];
    let plan = m.general().proof_rows::<false>(&docs).unwrap();
    assert!(plan.group.requires_non_ascii);
    assert!(plan.group.presence_only());
    assert!(!plan.use_shared);
    assert_eq!(m.batch_find(&docs), docs.map(|doc| m.find(doc)));
    assert_eq!(m.batch_find_all(&docs), docs.map(|doc| m.find_all(doc)));
    assert_eq!(m.batch_match_ids(&docs), docs.map(|doc| m.match_ids(doc)));
}

fn check_batch_proofs(matcher: &Matcher, rows: &[&str]) {
    let any = matcher.batch_find_any(rows);
    let exists = matcher.batch_is_match(rows);
    let first = matcher.batch_find(rows);
    let mut all = matcher.batch_find_all(rows);
    let mut ids = matcher.batch_match_ids(rows);
    for (i, &doc) in rows.iter().enumerate() {
        let mut expected = matcher.find_all(doc);
        assert_eq!(exists[i], !expected.is_empty(), "{doc}");
        assert_eq!(any[i].is_some(), exists[i], "{doc}");
        if let Some(id) = any[i] {
            assert!(expected.iter().any(|hit| hit.id == id), "{doc}");
        }
        expected.sort_by_key(|h| h.id);
        all[i].sort_by_key(|h| h.id);
        ids[i].sort_unstable();
        assert_eq!(all[i], expected, "{doc}");
        assert!(ids[i].iter().copied().eq(expected.iter().map(|h| h.id)));
        assert_eq!(first[i], matcher.find(doc));
    }
}

#[test]
fn reduced_ascii_view_can_settle_before_unicode_alternatives() {
    let mut b = Matcher::builder();
    for id in 0..65 {
        b = b.add_literal(id, Transform::NORMALIZE, format!("天气{id}"));
    }
    let m = b
        .add_expression(70, Transform::NORMALIZE, "乙丙|甲乙丙1日")
        .add_literal(71, Transform::NORMALIZE, "bank")
        .add_literal(72, Transform::NORMALIZE, "cash")
        .add_literal(73, Transform::NORMALIZE, "debit")
        .add_literal(74, Transform::NORMALIZE, "fee")
        .add_literal(75, Transform::NORMALIZE, "BANK")
        .build()
        .unwrap();
    let rules = m.general();
    assert!(!rules.first_literal_positions());
    let docs = ["BANK cash DEBIT fee", "甲乙丙㏠", "BANK BANK", "miss"].repeat(4);
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        let (group, _) = rules.aligned_literals(&docs).unwrap();
        assert!(std::ptr::eq(group, rules.ascii_literals().unwrap()));
        assert!(group.single_posting_literals());
    }
    check_batch_proofs(&m, &docs);
    let mut hits = m.find_all("BANK BANK");
    hits.sort_by_key(|hit| hit.id);
    assert_eq!(
        hits.iter()
            .map(|h| (h.id, h.start, h.end))
            .collect::<Vec<_>>(),
        [(71, 0, 4), (75, 0, 4)]
    );
    let hit = m.find("甲乙丙㏠").unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (70, 0, "甲乙丙㏠".len()));
}

#[test]
fn presence_proofs_keep_suffixes_and_late_vetoes_local_to_each_row() {
    let high = "term063 term064 term067 term068 term070 term071 term073 term074";
    let dense = format!(
        "{high} {}cash fee term127 {high}",
        "xbank xBANK ".repeat(16)
    );
    let veto = format!("{dense} stop");
    let cases: [&str; 9] = [
        "",
        &dense,
        &veto,
        "ank",
        "xbankz",
        "ＢＡＮＫ",
        "BANK",
        "nk",
        "bank",
    ];
    let rows: Vec<_> = cases.into_iter().cycle().take(131).collect();
    let mut words = ["bank", "ank", "stop", "nk", "xbankz", "cash", "fee"]
        .map(str::to_owned)
        .to_vec();
    words.extend((words.len()..128).map(|i| format!("term{i:03}")));
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let m = (0..words.len())
            .fold(Matcher::builder(), |builder, i| {
                let a = &words[i];
                let b = &words[(i + 1) % words.len()];
                let c = &words[(i + 2) % words.len()];
                builder.add_expression(i as u32, transform, format!("{a}&{b}~{c}"))
            })
            .build()
            .unwrap();
        let plan = m.general().proof_rows::<false>(&rows).unwrap();
        assert!(plan.use_shared);
        assert!(!m.general().proof_rows::<true>(&rows).unwrap().use_shared);
        let group = plan.group;
        assert!(group.route_limits.is_empty() && group.presence_only());
        assert!(group.aligned_masks().is_none());
        assert!(veto.len() < group.index.proof_row_limit());
        let ids = m.batch_match_ids(&rows);
        assert!(ids[1].contains(&0));
        assert!(!ids[2].contains(&0));
        assert!(ids[1].contains(&63) && ids[2].contains(&63));
        check_batch_proofs(&m, &rows);
    }
}

#[test]
fn batch_shared_counts_use_the_largest_threshold() {
    let dense = format!("{}a b007 c007", "A a ".repeat(30));
    let other = format!("{}a b007 c007", "A ".repeat(70));
    let spellings = [
        "a a a c007",
        "a b007 c007",
        "A a A b007 c007",
        "A A A c007",
        "A a a c007",
        "A a a c007 stop",
        "A A A c007 a",
        "a a",
        "",
        &dense,
        &other,
    ];
    let rows: Vec<_> = spellings.into_iter().cycle().take(137).collect();
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let mut builder = Matcher::builder();
        for n in 0..128 {
            let expr = if n % 2 == 0 {
                format!("a|d{n:03}&e{n:03}")
            } else {
                format!("a|b{n:03}{{2,}}&c{n:03}~stop")
            };
            builder = builder.add_expression(n, transform, expr);
        }
        let m = builder.build().unwrap();
        let group = &m.general().groups[0];
        // The first spelling, "a", must satisfy both subscriber thresholds.
        assert_eq!(group.route_limits.get(0), Some((0, 2)));
        assert_eq!(group.route_limits.get(1), None); // b001 is private.
        assert_eq!(
            group.route_limits.get(group.targets.len() - 1),
            Some((1, 1))
        ); // stop
        assert_eq!(group.route_limits.len(), 2);
        assert!(m.general().proof_rows::<false>(&rows).is_none());
        assert_eq!(
            m.general().proof_rows::<true>(&rows).map(|p| p.use_shared),
            (transform == Transform::NONE).then_some(true)
        );
        // Another spelling can settle one subscriber before the shared
        // spelling reaches the count required by a different rule.
        let first = format!("{}d000 e000 a c007", ".".repeat(64));
        assert_eq!(m.match_ids(&first), [0]);
        let mut both = m.match_ids(&format!("{first} a"));
        both.sort_unstable();
        assert_eq!(both, [0, 7]);
        assert_eq!(m.match_ids(&format!("{first} a stop")), [0]);
        check_batch_proofs(&m, &rows);
    }
}

#[test]
fn batch_shared_terms_preserve_crossing_alternatives_and_late_vetoes() {
    for veto in [false, true] {
        let mut b = Matcher::builder();
        for n in 0..128 {
            let mut term = if n % 2 == 0 {
                format!("a|b{n:03}&k|c{n:03}")
            } else {
                format!("a|d{n:03}&k|e{n:03}")
            };
            if veto {
                term.push_str("~z");
            }
            b = b.add_expression(n, Transform::NONE, term);
        }
        let m = b
            .add_expression(1000, Transform::NONE, "a|123456789kat")
            .build()
            .unwrap();
        let dense = format!("123456789kat{}z", "a ".repeat(120));
        let sparse = format!("{}{}", "x".repeat(220), "123456789kat");
        let cases = [
            &dense[..],
            &sparse,
            "123456789kat",
            "d001 a e001",
            "d001 a e001 z",
            "a",
            "a a a a a",
            "",
        ];
        let rows: Vec<_> = cases.into_iter().cycle().take(69).collect();
        let group = m.general().proof_rows::<false>(&rows).unwrap().group;
        assert!(!group.route_limits.is_empty() && group.presence_only());
        assert_eq!(m.general().direct_proofs(), !veto);
        let hits = m.batch_find_all(&rows);
        assert_eq!(hits[0].len(), if veto { 1 } else { 129 });
        let first = m.batch_find(&rows)[0].unwrap();
        assert_eq!((first.id, first.start, first.end), (1000, 0, 12));
        assert!(hits[0].contains(&first));
        check_batch_proofs(&m, &rows);
    }
}

#[test]
fn a_failed_guard_can_match_after_an_unrelated_shared_term_saturates() {
    let mut b = Matcher::builder();
    for n in 0..128 {
        b = b.add_expression(n, Transform::NONE, format!("a|b{n:03}&k|c{n:03}"));
    }
    let m = b
        .add_expression(1000, Transform::NONE, r"\bcat\b")
        .add_expression(1001, Transform::NONE, "cat&k")
        .build()
        .unwrap();
    // 'cat' first occurs inside a word. Only the second occurrence,
    // beyond the saved states, has both required boundaries.
    let miss = format!("bobcat {}k", "a ".repeat(48));
    let hit = format!("{miss} cat");
    let rows: Vec<_> = [miss.as_str(), hit.as_str()]
        .into_iter()
        .cycle()
        .take(68)
        .collect();
    assert!(m.general().proof_rows::<false>(&rows).is_none());
    let plan = m.general().proof_rows::<true>(&rows).unwrap();
    assert!(plan.use_shared && !plan.group.presence_only());
    let found = m.batch_find_all(&rows);
    for (i, hits) in found.iter().enumerate() {
        assert_eq!(hits.len(), 129 + i % 2);
        assert!(hits.iter().any(|h| h.id == 1001));
        let span = hits.iter().find(|h| h.id == 1000).map(|h| h.start..h.end);
        assert_eq!(span, (i % 2 == 1).then_some(hit.len() - 3..hit.len()));
    }
    check_batch_proofs(&m, &rows);
}

fn aligned_matcher(transform: Transform, alternatives: bool) -> Matcher {
    let builder = [
        "abcd", "bc", "ab", "day", "cat", "ear", "dog", "fee", "abc", "go", "tea", "口abc", "bar",
        "far", "key", "hello", "hill", "alpha", "zoo", "ice", "low", "cash", "beta", "sky", "plan",
        "rate", "hot", "time", "ago", "mark", "gear", "word",
    ]
    .into_iter()
    .enumerate()
    .fold(Matcher::builder(), |b, (i, k)| {
        b.add_literal(i as u32 + 10, transform, k)
    })
    .add_literal(1, transform, if transform.is_empty() { "ab" } else { "AB" });
    let builder = if alternatives {
        builder.add_expression(2, transform, "bc|abcd")
    } else {
        builder
    };
    builder.build().unwrap()
}

#[test]
fn normalized_batch_first_keeps_fallback_rows_and_alias_ties() {
    let m = aligned_matcher(Transform::NORMALIZE, false);
    let late = format!("{}ABC", ".".repeat(384));
    let docs = [
        "ABCD",
        "口ABC",
        "ab",
        "“aBcD”",
        "ＡＢＣＤ",
        "fee",
        "ﬀee",
        "",
        "no",
        "🍒",
        &late,
        "BC",
        "Alpha",
    ];
    for n in [7, 8, 63, 64, 65, 137] {
        let rows: Vec<_> = docs.iter().copied().cycle().take(n).collect();
        let result = m.batch_find(&rows);
        assert_eq!(result, rows.iter().map(|s| m.find(s)).collect::<Vec<_>>());
        assert_eq!(m.general().aligned_literal_first(&rows).is_some(), n >= 63);
    }
}

#[test]
fn aligned_batches_replace_rows_and_deliver_each_alias_once() {
    let dense = "abcd cat dog day fee tea ".repeat(12);
    let late = format!("{}abcd", ".".repeat(crate::search::MIN_EVIDENCE_BYTES));
    let samples = [
        &dense[..],
        "",
        "abcd",
        "口ABC",
        "aBcDaBcD",
        "ＡＢＣＤ",
        "ﬀee",
        &late,
        "bc",
        "ab",
        "xyz",
        "day",
        "cat",
        "ear",
        "dog",
        "fee",
    ];
    let docs: Vec<_> = samples.into_iter().cycle().take(137).collect();
    let mut hits = Vec::new();
    let mut ids = vec![vec![999]; 150];
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let m = aligned_matcher(transform, false);
        let (group, _) = m.general().aligned_literals(&docs).unwrap();
        assert!(group.single_posting_literals());
        for rows in [
            &docs[..],
            &docs[1..66],
            &docs[8..16],
            &docs[2..136],
            &docs[..0],
        ] {
            m.batch_find_all_into(rows, &mut hits);
            m.batch_match_ids_into(rows, &mut ids);
            assert_eq!((hits.len(), ids.len()), (rows.len(), rows.len()));
            let present = m.batch_is_match(rows);
            let witness = m.batch_find_any(rows);
            for (i, &doc) in rows.iter().enumerate() {
                let mut expected = m.find_all(doc);
                assert_eq!(present[i], !expected.is_empty());
                assert_eq!(witness[i].is_some(), present[i]);
                if let Some(id) = witness[i] {
                    assert!(expected.iter().any(|hit| hit.id == id));
                }
                expected.sort_unstable_by_key(|h| h.id);
                hits[i].sort_unstable_by_key(|h| h.id);
                ids[i].sort_unstable();
                assert_eq!(hits[i], expected, "{doc}");
                assert!(ids[i].iter().copied().eq(expected.iter().map(|h| h.id)));
            }
        }
    }

    // The earlier end of bc must not hide the earlier start of abcd.
    let m = aligned_matcher(Transform::NORMALIZE, true);
    let (group, _) = m.general().aligned_literals(&docs).unwrap();
    assert!(!group.single_posting_literals());
    check_batch_proofs(&m, &docs);
}

#[test]
fn batch_mask_ids_recheck_suffixes_and_keep_fallback_slots() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "card~stop")
        .add_expression(2, Transform::NONE, "ard~bad")
        .add_expression(3, Transform::NORMALIZE, "scard~deny")
        .add_expression(4, Transform::NORMALIZE, "bill~fee")
        .add_expression(5, Transform::NONE, "card&PIN~lost")
        .add_expression(6, Transform::NORMALIZE, "card&pin~lock")
        .build()
        .unwrap();
    let dense = "SCARD ".repeat(40) + "scard PIN stop deny";
    let short = " ".repeat(375) + "card PIN";
    let long = " ".repeat(376) + "card PIN";
    let examples = [
        "SCARD Card",
        "scard PIN",
        "CARD PIN",
        "card ＰＩＮ",
        "card pin",
        "scard STOP",
        "scard stop",
        "",
        "card PIN lost",
        "card PIN LOCK",
        "SCARD scard",
        "bill FEE",
        "bill deny",
        &dense,
        &short,
        &long,
    ];
    let docs: Vec<_> = examples.into_iter().cycle().take(131).collect();
    let group = m.general().proof_rows::<false>(&docs).unwrap().group;
    assert!(group.tagged_ids("card PIN").is_some());
    check_batch_proofs(&m, &docs);
    let mut output = vec![vec![123]; 140];
    for n in [131, 8, 65, 7, 64, 0, 129] {
        m.batch_match_ids_into(&docs[..n], &mut output);
        assert_eq!(output.len(), n);
        for (slot, text) in output.iter_mut().zip(&docs) {
            let mut expected = m.match_ids(text);
            expected.sort_unstable();
            slot.sort_unstable();
            assert_eq!(*slot, expected, "{text:?}");
        }
    }
}

#[test]
fn local_masks_expand_inherited_heads_at_the_word_limit() {
    let busy = "xbank ".repeat(40) + "xbankz zzz";
    let full = (0..29).fold("bank ank nk stop xbankz zzz".to_owned(), |row, i| {
        format!("{row} m{i:02} q{i:02}")
    });
    let cases: [&str; 10] = [
        &full,
        "",
        "xbank",
        "BANK",
        "bank stop",
        "xbankz",
        &busy,
        "ＢＡＮＫ",
        "m28",
        "m28 q28",
    ];
    let rows: Vec<_> = cases.into_iter().cycle().take(131).collect();
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        for n in [64, 65] {
            let first = if n == 64 {
                "bank~stop"
            } else {
                "bank|abc~stop"
            };
            let mut builder = Matcher::builder()
                .add_expression(0, transform, first)
                .add_expression(1, transform, "ank~stop")
                .add_expression(2, transform, "nk~stop")
                .add_expression(3, transform, "xbankz~zzz");
            for i in 0..29 {
                builder = builder.add_expression(i + 4, transform, format!("m{i:02}~q{i:02}"));
            }
            let m = builder.build().unwrap();
            let group = m.general().proof_rows::<false>(&rows).unwrap().group;
            assert!(group.local_masks().is_some());
            assert_eq!(group.literal_count(), n);
            check_batch_proofs(&m, &rows);
        }
    }
}

#[test]
fn batch_mask_ids_preserve_all_local_rules_and_late_vetoes() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let mut builder = Matcher::builder();
        for n in 0..64 {
            builder =
                builder.add_expression(n, transform, format!("x{n:02}~z{n:02}~g{n:02}~k{n:02}"));
        }
        let m = builder.build().unwrap();
        let dense = "x63 ".repeat(30) + "x00 x25 z63 z00";
        let all = (0..64).fold("a".to_string(), |row, i| format!("{row} x{i:02}"));
        let veto = (0..64).fold("a".to_string(), |row, i| format!("{row} z{i:02}"));
        let texts = [
            "a x63",
            "A X00",
            "a x00 z00",
            "a x00 x63",
            &dense,
            &all,
            &veto,
            "Ａ Ｘ６３",
            "",
        ];
        let docs: Vec<_> = texts.into_iter().cycle().take(135).collect();
        let group = m.general().proof_rows::<false>(&docs).unwrap().group;
        assert!(group.local_masks().is_some());
        let mut ids = m.batch_match_ids(&docs);
        for (row, text) in ids.iter_mut().zip(docs) {
            row.sort_unstable();
            let mut want = m.match_ids(text);
            want.sort_unstable();
            assert_eq!(*row, want, "{text:?}");
        }
    }
}

#[test]
fn aligned_position_delivery_keeps_unfinished_subscribers_live() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, r"\bcat\b~stop")
        .add_expression(2, Transform::NORMALIZE, "cat{2,}~deny")
        .add_expression(3, Transform::NONE, "PIN&cat~lost")
        .add_expression(4, Transform::NORMALIZE, "pin&at|tiger~fee")
        .add_expression(5, Transform::NONE, "cat{3,}~lock")
        .build()
        .unwrap();
    let text = "pin scatter CAT cat PIN cat";
    let docs = [
        text,
        "x",
        "cat",
        "cat CAT",
        "pin cat pin",
        "cat cat",
        "CAT",
        "CAT cat",
        "cat cat cat lock",
        "cat cat stop",
        "ｃａｔ cat",
        "",
    ];
    let group = m.general().proof_rows::<true>(&docs).unwrap().group;
    assert!(group.ascii_folded && !group.uncounted);
    let mut spans: Vec<_> = m
        .find_all(text)
        .into_iter()
        .map(|h| (h.id, &text[h.range()]))
        .collect();
    spans.sort_unstable();
    assert_eq!(
        spans,
        [
            (1, "cat"),
            (2, "catter CAT"),
            (3, "catter CAT cat PIN"),
            (4, "pin scat"),
            (5, "catter CAT cat PIN cat")
        ]
    );
    assert_eq!(m.find(text).unwrap().id, 4);
    check_batch_proofs(&m, &docs);
}

#[test]
fn dense_rows_keep_suffix_counts_across_lane_refills_and_tiles() {
    let m = [
        "x{47}",
        "xx{47}",
        "x{383}",
        "xyz&yz",
        "yz~stop",
        "x{48,}~stop",
        "a&b",
        "j|s",
    ]
    .into_iter()
    .enumerate()
    .fold(Matcher::builder(), |builder, (id, expr)| {
        builder.add_expression(id as u32, Transform::NONE, expr)
    })
    .build()
    .unwrap();
    let dense = "x".repeat(383);
    let fallback = "x".repeat(384);
    let exact = "x".repeat(48);
    let crossing = format!("{exact}yz");
    let veto = format!("{}yz stop", "x".repeat(47));
    let samples: [&str; 13] = [
        &dense, &crossing, &dense, &veto, "", "miss", "xyz", &fallback, "j", "🦊", &crossing,
        &exact, "x",
    ];
    let docs: Vec<_> = samples.into_iter().cycle().take(131).collect();
    assert!(m.general().proof_rows::<true>(&docs).is_some());
    check_batch_proofs(&m, &docs);
}

#[test]
fn counted_rows_keep_exact_case_and_reset_after_refills() {
    let dense = format!("{} PIN PIN PIN snow", "a".repeat(96));
    let long = format!("{}PIN PIN PIN", " ".repeat(4096));
    let samples = [
        "PIN PIN PIN",
        "pin pin pin",
        "PIN pin PIN",
        "ＰＩＮ PIN PIN",
        "PIN PIN PIN STOP",
        "aa",
        "aa snow",
        "aa PIN PIN PIN",
        &dense,
        "PIN PIN",
        "",
        &long,
        "p017 p017 p017",
        "p017 p017 p017 deny017",
    ];
    let rows: Vec<_> = samples.into_iter().cycle().take(137).collect();
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let mut builder = Matcher::builder()
            .add_expression(7, transform, "PIN{3,}~stop")
            .add_expression(8, transform, "a|aa{3,}~snow");
        for i in 0..24 {
            builder =
                builder.add_expression(100 + i, transform, format!("p{i:03}{{3,}}~deny{i:03}"));
        }
        let m = builder.build().unwrap();
        assert!(m.general().counted_index().is_some());
        let group = m.general().proof_rows::<false>(&rows).unwrap().group;
        assert!(group.route_limits.is_empty());
        check_batch_proofs(&m, &rows);
    }
}

#[test]
fn guarded_counts_recheck_neighbors_after_batch_refills() {
    let dense = format!("{}a a", "xa ".repeat(48));
    let veto = format!("{dense} deny");
    let upper = format!("{dense} a");
    let rows: Vec<_> = [dense.as_str(), &veto, &upper, "a a", "xa xa", "", "Ａ a"]
        .into_iter()
        .cycle()
        .take(137)
        .collect();
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let mut builder = Matcher::builder()
            .add_expression(7, transform, r"\ba\b{2}~deny")
            .add_expression(8, transform, "a{3,}~snow");
        for i in 0..24 {
            builder =
                builder.add_expression(100 + i, transform, format!("p{i:03}{{3,}}~deny{i:03}"));
        }
        let m = builder.build().unwrap();
        assert!(m.general().counted_index().is_some());
        if transform == Transform::NONE {
            assert!(m.general().proof_rows::<true>(&rows).is_some());
        }
        check_batch_proofs(&m, &rows);
    }
}

#[test]
fn asymmetric_views_agree_with_independent_rule_scans() {
    let docs = [
        "",
        "STOP",
        "a",
        "A",
        "Ａ",
        "Ａa",
        "Aa台",
        "a ab",
        "a A a deny",
        "a a deny",
        "aa stop",
        "A A",
        "abＡ",
        "A x stop",
        "a.b",
        "㍿",
        "会社",
        "㍿会社",
        "™",
        "™猫™",
        "猫Ａ猫",
        "猫 a 猫",
        "X x",
        "q~w",
        "q",
        "bc c",
        "ＢＣ q~w stop",
    ];
    let mut texts: Vec<_> = docs.iter().map(|s| s.to_string()).collect();
    for len in [63, 384, 4096, 8192] {
        texts.push(format!("{} a A a stop", "X".repeat(len)));
        texts.push(format!("{} a a ㍿", " ".repeat(len)));
    }
    let rows: Vec<_> = texts.iter().map(String::as_str).cycle().take(137).collect();
    for (direct, complex) in [
        (Transform::NONE, Transform::NORMALIZE),
        (Transform::NORMALIZE, Transform::NONE),
    ] {
        for conditions in [
            ["a&b~stop", "猫~deny", "a&会社", "x~stop"],
            [
                r"\ba\b{2,}~deny",
                r"\b猫\b~deny",
                "x|xx{2,4}~stop",
                "tm~stop",
            ],
        ] {
            let mut combined = Matcher::builder()
                .add_literal(73, direct, "q~w")
                .add_expression(89, direct, "bc|c");
            let mut references = vec![
                Matcher::builder()
                    .add_literal(73, direct, "q~w")
                    .build()
                    .unwrap(),
                Matcher::builder()
                    .add_expression(89, direct, "bc|c")
                    .build()
                    .unwrap(),
            ];
            for (i, (scope, expr)) in ["a", "x", "猫", "会社", "A", "ab", "㍿", "Ｂ"]
                .into_iter()
                .map(|s| (direct, s))
                .chain(conditions.into_iter().map(|s| (complex, s)))
                .enumerate()
            {
                let id = (17 * i % 13) as u32;
                combined = combined.add_expression(id, scope, expr);
                references.push(
                    Matcher::builder()
                        .add_expression(id, scope, expr)
                        .build()
                        .unwrap(),
                );
            }
            let m = combined.build().unwrap();
            assert_eq!(m.general().groups.len(), 2);
            assert!(
                m.general().combined_index().is_some(),
                "{direct:?} {conditions:?}"
            );
            for text in &texts {
                let mut expected: Vec<_> =
                    references.iter().flat_map(|r| r.find_all(text)).collect();
                expected.sort_by_key(|h| (h.start, h.end, h.id));
                let mut hits = m.find_all(text);
                hits.sort_by_key(|h| (h.start, h.end, h.id));
                assert_eq!(hits, expected, "{direct:?} {text}");
                assert_eq!(m.find(text), expected.first().copied(), "{direct:?} {text}");
                let mut ids = m.match_ids(text);
                ids.sort_unstable();
                let mut wanted: Vec<_> = expected.iter().map(|h| h.id).collect();
                wanted.sort_unstable();
                assert_eq!(ids, wanted, "{direct:?} {text}");
                assert_eq!(m.is_match(text), !ids.is_empty());
                if let Some(id) = m.find_any(text) {
                    assert!(ids.contains(&id));
                } else {
                    assert!(ids.is_empty());
                }
            }
            check_batch_proofs(&m, &rows);
        }
    }
}

#[test]
fn counted_labels_keep_source_spans_and_normalized_neighbors() {
    let t = Transform::NORMALIZE;
    for guarded in [false, true] {
        let first = if guarded {
            r"\b猫\b{2}~deny"
        } else {
            "猫{2}~deny"
        };
        let m = Matcher::builder()
            .add_expression(3, t, first)
            .add_expression(7, t, "会社{2,}~禁止")
            .add_expression(8, t, "猫猫{2,}~停")
            .build()
            .unwrap();
        let (group, _) = m.general().counted_index().unwrap();
        assert!(group.normalized.is_some());
        let separate = [(3, first), (7, "会社{2,}~禁止"), (8, "猫猫{2,}~停")].map(|(id, expr)| {
            Matcher::builder()
                .add_expression(id, t, expr)
                .build()
                .unwrap()
        });
        let mut docs = Vec::new();
        for n in [0, 9, 22, 60, 1400] {
            let pad = "雪".repeat(n);
            for suffix in [
                "猫 猫",
                "猫 猫 猫",
                "猫Ａ 猫",
                "猫猫猫",
                "猫 猫 ＤＥＮＹ",
                "会社㍿",
                "㍿会社禁止",
                "猫 猫㍿ 猫",
                "猫™猫 猫",
                "猫 猫 ㍿会社",
            ] {
                let text = format!("雪 {pad} {suffix}");
                let mut hits = m.find_all(&text);
                let mut expected: Vec<_> =
                    separate.iter().flat_map(|r| r.find_all(&text)).collect();
                hits.sort_by_key(|h| (h.start, h.end, h.id));
                expected.sort_by_key(|h| (h.start, h.end, h.id));
                assert_eq!(hits, expected, "{suffix}");
                assert_eq!(m.find(&text), expected.first().copied());
                let mut ids = m.match_ids(&text);
                ids.sort_unstable();
                let mut wanted: Vec<_> = expected.iter().map(|h| h.id).collect();
                wanted.sort_unstable();
                assert_eq!(ids, wanted, "{suffix}");
                assert_eq!(m.is_match(&text), !ids.is_empty());
                docs.push(text);
            }
        }
        check_batch_proofs(&m, &docs.iter().map(String::as_str).collect::<Vec<_>>());
    }
}

#[test]
fn normalized_literal_positions_without_expression_targets() {
    let m = Matcher::builder()
        .add_literal(1, Transform::NORMALIZE, "猫")
        .add_literal(2, Transform::NORMALIZE, "狗")
        .build()
        .unwrap();
    let docs = ["猫狗", "狗猫", "雪", "猫狗猫"];
    for (row, text) in m.batch_find_all(&docs).iter().zip(docs) {
        let hits = m.find_all(text);
        assert_eq!(hits.len(), if text == "雪" { 0 } else { 2 });
        assert_eq!(*row, hits);
        for hit in hits {
            assert_eq!(
                &text[hit.start..hit.end],
                if hit.id == 1 { "猫" } else { "狗" }
            );
        }
    }
}

#[test]
fn counted_labels_resume_crossing_an_expansion_once() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, "猫株{2,}~停")
        .add_expression(2, Transform::NORMALIZE, "雪{2,}~雨")
        .build()
        .unwrap();
    let (group, _) = m.general().counted_index().unwrap();
    let text = "猫株 猫㍿";
    assert!(group.normalized_index(text).is_some());
    let hit = m.find(text).unwrap();
    assert_eq!((hit.id, hit.start, hit.end), (1, 0, text.len()));
    assert_eq!(m.match_ids(text), [1]);
    assert_eq!(m.find_all(text), [hit]);
    for miss in ["猫株 ㍿", "猫株 猫㍿停"] {
        assert_eq!(m.find(miss), None);
        assert!(m.match_ids(miss).is_empty());
        assert!(!m.is_match(miss));
    }
}

#[test]
fn folded_positions_agree_with_case_aligned_raw_input() {
    for guarded in [false, true] {
        let build = |t| {
            let first = if guarded {
                r"\bcat\b{2,}~deny"
            } else {
                "cat{2,}~deny"
            };
            let mut builder = Matcher::builder()
                .add_expression(1, t, first)
                .add_expression(2, t, "cat{3,}~stop")
                .add_expression(3, t, "at&dog~pause");
            for i in 0..32 {
                builder =
                    builder.add_expression(4 + i, t, format!("key{i:02}&tag{i:02}~skip{i:02}"));
            }
            builder.build().unwrap()
        };
        let m = build(Transform::NORMALIZE);
        let reference = build(Transform::NONE);
        assert_eq!(m.compiled.rule_count(), 35);
        let group = &m.general().groups[0];
        assert!(group.ascii_folded && !group.targets.is_empty() && group.local_anchors().is_none());
        let mut docs = vec![];
        for n in [0, 15, 255, 800] {
            let pad = "CAT ".repeat(n);
            for suffix in [
                "Cat cAt! DOG",
                "scat Cat DOG",
                "cAT CAT CAT DENY",
                "KEY31 TAG31 STOP",
                "cat CAT key31 SKIP31 TAG31",
                "DOG caT CAT CAT STOP",
            ] {
                let text = format!("{pad}{suffix}");
                let raw = text.to_ascii_lowercase();
                let mut expected = reference.find_all(&raw);
                let mut actual = m.find_all(&text);
                expected.sort_by_key(|h| h.id);
                actual.sort_by_key(|h| h.id);
                assert_eq!(actual, expected, "{n} {suffix}");
                assert_eq!(m.find(&text), reference.find(&raw));
                docs.push(text);
            }
        }
        check_batch_proofs(&m, &docs.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(m.match_ids("CAT ＣＡＴ"), [1]);
        assert!(m.find_all("CAT ＣＡＴ ＤＥＮＹ").is_empty());
    }
}

#[test]
fn short_proofs_interleave_without_sharing_counts_with_long_rows() {
    let words = [
        "丙丁", "上海", "冬雪", "北京", "夏日", "山川", "春天", "秋季",
    ];
    let mut builder = Matcher::builder();
    for (i, a) in words.iter().enumerate() {
        let b = words[(i + 1) % words.len()];
        let c = words[(i + 2) % words.len()];
        builder = builder.add_expression(i as u32, Transform::NONE, format!("{a}{{2,4}}&{b}~{c}"));
    }
    let m = builder.build().unwrap();
    let at = |n: usize| format!("{}上海丙丁丙丁", ".".repeat(n - 18));
    let (short, medium, long) = (at(127), at(128), at(512));
    let rows: Vec<&str> = [
        "丙丁上海",
        "丙丁上海丙丁",
        "丙丁上海丙丁冬雪",
        "",
        &short,
        &medium,
        &long,
        "丙丁丙丁丙丁丙丁丙丁上海",
    ]
    .into_iter()
    .cycle()
    .take(137)
    .collect();
    let group = m.general().proof_rows::<true>(&rows).unwrap().group;
    if matches!(group.index, crate::search::Index::Prefix(_)) {
        assert!(
            m.general()
                .proof_rows::<true>(&[medium.as_str(); 32])
                .is_none()
        );
        assert!(
            m.general()
                .proof_rows::<true>(&[short.as_str(); 32])
                .is_some()
        );
    }
    check_batch_proofs(&m, &rows);
}

#[test]
fn ascii_subset_never_hides_an_unmodified_unicode_row() {
    let m = ["猫", "abc", "card", "bank", "fee", "money", "会社"]
        .into_iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, w)| {
            b.add_literal(i as u32, Transform::NORMALIZE, w)
        })
        .build()
        .unwrap();
    let mut docs = vec!["CARD bank"; 137];
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().aligned_literals(&docs).is_some());
    }
    check_batch_proofs(&m, &docs);
    let saturated = format!("ABC CARD BANK FEE MONEY {}", "abc ".repeat(80));
    // A full fallback tile must not disable later ASCII rows.
    docs[..64].fill("猫");
    docs[64] = &saturated;
    docs[66] = "猫";
    docs[136] = "㍿";
    docs[1] = "";
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().aligned_literals(&docs).is_some());
    }
    check_batch_proofs(&m, &docs);
    let witnesses = m.batch_find_any(&docs);
    let matched = m.batch_is_match(&docs);
    for (i, text) in docs.iter().enumerate() {
        let ids = m.match_ids(text);
        assert_eq!(matched[i], !ids.is_empty());
        assert_eq!(witnesses[i].is_some(), matched[i]);
        if let Some(id) = witnesses[i] {
            assert!(ids.contains(&id));
        }
    }
}

#[test]
fn alternative_rows_preserve_suffixes_aliases_and_earlier_starts() {
    let dense = format!("{}applepiex", "bank ".repeat(28));
    let long = format!("{}applepiex", "bank".repeat(120));
    let inputs = [
        "pie applepiex",
        "applepiex",
        "bank cash",
        &dense,
        "bank pie",
        "BANK",
        "",
        "ＵＳＤ cash",
        "bank cash applepiex",
        "ﬁ applepiex",
        &long,
        "no hit",
    ];
    let mut texts = inputs.into_iter().cycle().take(137).collect::<Vec<_>>();
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let mut builder = Matcher::builder()
            .add_expression(1, transform, "bank|applepiex")
            .add_expression(2, transform, "pie|applepiex")
            .add_expression(3, transform, "cash|piex")
            .add_expression(u32::MAX, transform, "usd|applepiex");
        for i in 0..32 {
            builder = builder.add_expression(100 + i, transform, format!("bank|word{i}"));
        }
        let m = builder.build().unwrap();
        if transform == Transform::NONE || crate::views::NORMALIZE_ASCII_FOLD_SAFE {
            let (group, _) = m.general().aligned_literals(&texts).unwrap();
            assert!(!group.single_posting_literals());
        }
        check_batch_proofs(&m, &texts);
        let mut hits = m.batch_find_all(&texts);
        let mut ids = m.batch_match_ids(&texts);
        texts.rotate_left(7);
        m.batch_find_all_into(&texts, &mut hits);
        m.batch_match_ids_into(&texts, &mut ids);
        for (i, text) in texts.iter().enumerate() {
            let mut expected = m.find_all(text);
            expected.sort_by_key(|h| h.id);
            hits[i].sort_by_key(|h| h.id);
            ids[i].sort_unstable();
            assert_eq!(hits[i], expected);
            assert!(ids[i].iter().copied().eq(expected.iter().map(|h| h.id)));
        }
    }
}

#[test]
fn settled_alternatives_keep_new_suffixes_across_tile_boundaries() {
    for p in [Transform::NONE, Transform::NORMALIZE] {
        check_settled_rows(p);
    }
}

fn check_settled_rows(p: Transform) {
    let mut b = Matcher::builder()
        .add_expression(1, p, "card|bank")
        .add_expression(2, p, "ank|coin")
        .add_expression(3, p, "he|the")
        .add_expression(4, p, "boo|boon");
    for n in 0..80 {
        b = b.add_expression(n + 5, p, format!("card|word{n}"));
    }
    let m = b.build().unwrap();
    let dense = format!("{}bank the boon", "card ".repeat(42));
    let rows: Vec<_> = [
        "card bank the boon",
        "bank",
        "",
        "ＣＡＲＤ bank",
        "猫bank",
        "BANK",
        "boo",
        &dense,
    ]
    .into_iter()
    .cycle()
    .take(195)
    .collect();
    if p == Transform::NONE || crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().first_literal_positions());
        assert!(m.general().aligned_literals(&rows).is_some());
    }
    check_batch_proofs(&m, &rows);
    for (text, hits) in rows.iter().zip(m.batch_find_all(&rows)) {
        if *text != "card bank the boon" {
            continue;
        }
        for (id, word) in [(1, "card"), (2, "ank"), (3, "the"), (4, "boo")] {
            let hit = hits.iter().find(|h| h.id == id).unwrap();
            assert_eq!(&text[hit.start..hit.end], word);
        }
    }
}

#[test]
fn raw_alternatives_preserve_case_unicode_and_source_offsets() {
    let p = Transform::NONE;
    let m = Matcher::builder()
        .add_expression(0, p, "猫|狗")
        .add_expression(1, p, "bank|cat")
        .add_expression(2, p, "ank|猫")
        .add_expression(3, p, "BANK|dog")
        .build()
        .unwrap();
    assert!(m.general().first_literal_positions());
    let rows = [
        "猫bank",
        "ＢＡＮＫ",
        "狗BANK",
        "bank猫",
        "Cat",
        "ank",
        "cat",
        "猫",
    ];
    check_batch_proofs(&m, &rows);
    for (i, expected) in [
        (0, &[(0, 0, 3), (1, 3, 7), (2, 0, 3)][..]),
        (1, &[][..]),
        (2, &[(0, 0, 3), (3, 3, 7)][..]),
        (3, &[(0, 4, 7), (1, 0, 4), (2, 1, 4)][..]),
        (4, &[][..]),
    ] {
        let mut got: Vec<_> = m
            .find_all(rows[i])
            .into_iter()
            .map(|h| (h.id, h.start, h.end))
            .collect();
        got.sort_unstable();
        assert_eq!(got, expected);
    }
}

#[test]
fn raw_alternatives_preserve_later_improvements_after_all_ids() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "b|abc")
        .add_expression(2, Transform::NONE, "b|xyz")
        .build()
        .unwrap();
    assert!(!m.general().first_literal_positions());
    for mut hits in std::iter::once(m.find_all("abc")).chain(m.batch_find_all(&["abc"; 16])) {
        hits.sort_by_key(|h| h.id);
        assert_eq!(
            hits.iter()
                .map(|h| (h.id, h.start, h.end))
                .collect::<Vec<_>>(),
            [(1, 0, 3), (2, 1, 2)]
        );
    }
}

#[test]
fn alternative_mask_rows_cover_all_bits_and_preserve_suffixes() {
    for count in [63, 64, 65] {
        let p = Transform::NORMALIZE;
        let mut b = Matcher::builder()
            .add_expression(0, p, "card|bank")
            .add_expression(1, p, "ank|coin");
        for i in 2..count {
            b = b.add_expression(i, p, format!("card|word{i:03}|term{i:03}"));
        }
        let m = b.build().unwrap();
        let long = format!("{}card bank", "coin ".repeat(90));
        let rows = [
            "card bank",
            "word063",
            "ＣＡＲＤ",
            "",
            "coin",
            "bank",
            &long,
            "no hit",
        ];
        let rows: Vec<_> = rows.into_iter().cycle().take(139).collect();
        if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
            let (group, _) = m.general().aligned_literals(&rows).unwrap();
            assert!(m.general().first_literal_positions());
            assert_eq!(group.literal_masks().is_some(), count <= 64);
        }
        check_batch_proofs(&m, &rows);
        let mut ids = vec![u32::MAX];
        m.compiled.append_match_ids("card bank", &mut ids);
        assert_eq!(ids[0], u32::MAX);
        ids[1..].sort_unstable();
        assert!(ids[1..].iter().copied().eq(0..count));
        let hits = m.find_all("card bank");
        let suffix = hits.iter().find(|hit| hit.id == 1).unwrap();
        assert_eq!((suffix.start, suffix.end), (6, 9));
    }
}

#[test]
fn alternative_mask_rows_map_local_bits_across_unicode_fallbacks() {
    let p = Transform::NORMALIZE;
    let mut b = Matcher::builder();
    for i in 0..90 {
        b = b.add_literal(i, p, format!("天气{i}"));
    }
    b = b.add_expression(100, p, "card|bank");
    for i in 101..163 {
        b = b.add_expression(i, p, format!("card|word{i:03}"));
    }
    let m = b.add_expression(u32::MAX, p, "ank|coin").build().unwrap();
    let rows = [
        "card bank",
        "ＣＡＲＤ bank 天气0",
        "",
        "coin",
        "card",
        "word162",
    ];
    let rows: Vec<_> = rows.into_iter().cycle().take(133).collect();
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        let (group, _) = m.general().aligned_literals(&rows).unwrap();
        assert_eq!(group.rules.len(), 64);
        assert!(group.literal_masks().is_some());
        assert!(m.general().first_literal_positions());
    }
    check_batch_proofs(&m, &rows);
    for (row, start) in [(0, 6), (1, 14)] {
        let mut ids = m.match_ids(rows[row]);
        ids.sort_unstable();
        let mut expected: Vec<_> = (100..163).chain([u32::MAX]).collect();
        if row == 1 {
            expected.insert(0, 0);
        }
        assert_eq!(ids, expected);
        let hits = m.find_all(rows[row]);
        let hit = hits.iter().find(|h| h.id == u32::MAX).unwrap();
        assert_eq!((hit.start, hit.end), (start, start + 3));
    }
}

#[test]
fn alternative_rows_preserve_distinct_suffixes_after_rule_repeats() {
    for p in [Transform::NONE, Transform::NORMALIZE] {
        let mut b = Matcher::builder()
            .add_expression(0, p, "card|bank")
            .add_expression(1, p, "ank|coin");
        for id in 2..130 {
            b = b.add_expression(id, p, format!("word{id:03}|term{id:03}"));
        }
        let m = b.build().unwrap();
        let long = "card bank ".repeat(50);
        let rows = [
            "card card bank bank",
            "term129",
            "",
            "ＣＡＲＤ bank",
            &long,
            "bank",
            "coin",
            "word128 term128",
            "absent",
            "card",
        ];
        let rows: Vec<_> = rows.into_iter().cycle().take(139).collect();
        if p == Transform::NONE || crate::views::NORMALIZE_ASCII_FOLD_SAFE {
            let (group, _) = m.general().aligned_literals(&rows).unwrap();
            assert!(m.general().first_literal_positions());
            assert!(group.literal_masks().is_none());
            assert!(group.single_subscribers().is_some());
        }
        check_batch_proofs(&m, &rows);
        let results = m.batch_find_all(&rows);
        let suffix = results[0].iter().find(|hit| hit.id == 1).unwrap();
        assert_eq!((suffix.start, suffix.end), (11, 14));
    }
}

#[test]
fn alternative_mask_rows_include_inherited_suffix_chains_only_for_ids() {
    for p in [Transform::NONE, Transform::NORMALIZE] {
        let mut builder = Matcher::builder()
            .add_expression(100, p, "bank|banker")
            .add_expression(200, p, "ank|coin")
            .add_expression(u32::MAX, p, "nk|fee")
            .add_expression(300, p, "xbankz|cash");
        for i in 0..24 {
            builder = builder.add_expression(i, p, format!("word{i:02}|term{i:02}"));
        }
        let matcher = builder.build().unwrap();
        // The trie prefix "xbank" inherits bank, which proves ank and nk.
        // For positions each suffix keeps its own start and bank beats banker.
        let rows: Vec<_> = [
            "xbank",
            "banker",
            "coin bank",
            "ＢＡＮＫ",
            "",
            "fee",
            "no hit",
        ]
        .into_iter()
        .cycle()
        .take(137)
        .collect();
        if p == Transform::NONE || crate::views::NORMALIZE_ASCII_FOLD_SAFE {
            let (group, _) = matcher.general().aligned_literals(&rows).unwrap();
            assert!(matcher.general().first_literal_positions());
            assert!(group.literal_masks().is_some());
        }
        check_batch_proofs(&matcher, &rows);
        let mut results = matcher.batch_find_all(&rows);
        for (row, offset) in [(0, 1), (1, 0)] {
            results[row].sort_by_key(|hit| hit.id);
            let spans: Vec<_> = results[row]
                .iter()
                .map(|h| (h.id, h.start, h.end))
                .collect();
            assert_eq!(
                spans,
                [
                    (100, offset, offset + 4),
                    (200, offset + 1, offset + 4),
                    (u32::MAX, offset + 2, offset + 4)
                ]
            );
        }
    }
}

#[test]
fn normalized_ids_resume_counts_and_vetoes_across_a_projection() {
    let p = Transform::NORMALIZE;
    let counts = Matcher::builder()
        .add_expression(11, p, "猫株{2,}")
        .add_expression(12, p, "猫株{2,}")
        .add_expression(13, p, r"\b猫\b{2,}")
        .build()
        .unwrap();
    let veto = Matcher::builder()
        .add_expression(21, p, "猫{2,}&山&河&海~会社")
        .add_expression(22, p, "雪{2,}")
        .build()
        .unwrap();
    for (matcher, cases) in [
        (
            &counts,
            &[
                ("猫株 ㍿", &[] as &[u32]),
                ("猫株 猫㍿", &[11, 12]),
                ("猫 猫㏠", &[]),
                ("猫 ㏠猫", &[]),
                ("猫 猫", &[13]),
            ][..],
        ),
        (
            &veto,
            &[
                ("猫猫山河海㍿", &[] as &[u32]),
                ("猫猫山河海雪雪㍿", &[22]),
                ("猫猫山河海", &[21]),
            ][..],
        ),
    ] {
        let group = &matcher.general().groups[0];
        assert!(group.normalized_index(cases[0].0).is_some());
        assert!(group.view_masks().is_none() && group.local_anchors().is_none());
        assert!(matcher.general().counted_index().is_none());
        let rows = cases
            .iter()
            .cycle()
            .take(80)
            .map(|c| c.0)
            .collect::<Vec<_>>();
        let any = matcher.batch_find_any(&rows);
        let found = matcher.batch_is_match(&rows);
        for (i, &text) in rows.iter().enumerate() {
            let expected = cases[i % cases.len()].1;
            let mut ids = matcher.match_ids(text);
            ids.sort_unstable();
            assert_eq!(ids, expected, "{text:?}");
            assert_eq!(matcher.is_match(text), !ids.is_empty());
            assert_eq!(found[i], !ids.is_empty());
            for answer in [any[i], matcher.find_any(text)] {
                assert_eq!(answer.is_some(), !ids.is_empty());
                assert!(answer.is_none_or(|id| ids.contains(&id)));
            }
        }
    }
}

#[test]
fn normalized_ids_preserve_distinct_thresholds_across_an_expansion() {
    let p = Transform::NORMALIZE;
    let mut builder = Matcher::builder().add_expression(10, p, "雪{2,}");
    for threshold in 2..=9 {
        builder = builder.add_expression(threshold, p, format!("猫株{{{threshold},}}"));
    }
    let matcher = builder.build().unwrap();
    let group = &matcher.general().groups[0];
    assert!(group.normalized_index("猫株 猫㍿").is_some());
    assert!(!group.route_limits.is_empty() && group.local_anchors().is_none());
    // A scalar prefix can prove a witness immediately. If the second
    // hit needs projection, the retiring byte scan leaves a nomination.
    let rules = matcher.general();
    let mut scratch = crate::query::Scratch::new();
    scratch.ids.clear();
    let goal = crate::query::Goal::Witness;
    assert!(
        rules
            .joined_proofs("猫株 猫株 猫㍿", &mut scratch, goal)
            .is_break()
    );
    scratch.ids.clear();
    assert!(
        rules
            .joined_proofs("猫株 猫㍿", &mut scratch, goal)
            .is_continue()
    );
    assert!(scratch.ids.matching_indices(rules).next().is_some());
    for (text, expected) in [
        ("猫株 ㍿", &[][..]),
        ("猫株 猫㍿", &[2][..]),
        ("猫株 猫株 猫㍿", &[2, 3][..]),
        ("雪 猫株 雪", &[10][..]),
    ] {
        let mut ids = matcher.match_ids(text);
        ids.sort_unstable();
        assert_eq!(ids, expected, "{text:?}");
        assert_eq!(matcher.is_match(text), !ids.is_empty());
    }
}

#[test]
fn independent_edge_facts_keep_their_first_accepted_span() {
    for p in [Transform::NONE, Transform::NORMALIZE] {
        let matcher = Matcher::builder()
            .add_expression(11, p, "cat~zzz")
            .add_expression(12, p, r"\bcat\b~zzz")
            .add_expression(13, p, r"\bcat\b&dog~zzz")
            .add_expression(14, p, r"\b猫\b~会社")
            .build()
            .unwrap();
        assert!(
            matcher.general().groups[0]
                .view_masks()
                .unwrap()
                .direct_positions
        );
        for (text, expected) in [
            (
                "xcat cat dog 猫",
                &[(11, 1, 4), (12, 5, 8), (13, 5, 12), (14, 13, 16)][..],
            ),
            (
                "猫 xcat cat dog",
                &[(11, 5, 8), (12, 9, 12), (13, 9, 16), (14, 0, 3)][..],
            ),
            ("xcat cat dog", &[(11, 1, 4), (12, 5, 8), (13, 5, 12)][..]),
            ("cat dog zzz", &[][..]),
            ("xcat catz dog", &[(11, 1, 4)][..]),
            ("猫x 猫", &[(14, 5, 8)][..]),
        ] {
            let mut hits = matcher.find_all(text);
            hits.sort_by_key(|m| m.id);
            assert_eq!(
                hits.iter()
                    .map(|m| (m.id, m.start, m.end))
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(
                matcher.find(text),
                hits.iter().min_by_key(|m| (m.start, m.end, m.id)).copied()
            );
        }
        let group = &matcher.general().groups[0];
        assert!(
            group
                .view_masks()
                .unwrap()
                .positions(group, "猫 xcat cat dog", &mut [(0, 0); 64])
                .is_some()
        );
        assert_eq!(matcher.is_match("猫 ㍿"), p == Transform::NONE);
        assert_eq!(matcher.find("猫 ㍿").is_some(), p == Transform::NONE);
        let alternatives = Matcher::builder()
            .add_expression(1, p, r"\babcd\b|b~zzz")
            .add_expression(2, p, "dog~zzz")
            .build()
            .unwrap();
        assert!(
            !alternatives.general().groups[0]
                .view_masks()
                .unwrap()
                .direct_positions
        );
        let hit = alternatives.find("abcd").unwrap();
        assert_eq!((hit.start, hit.end), (0, 4));
    }
}

#[test]
fn folded_edge_positions_keep_later_whole_words() {
    let p = Transform::NORMALIZE;
    let matcher = Matcher::builder()
        .add_expression(1, p, "cat~skip")
        .add_expression(2, p, r"\bcat\b~omit")
        .add_expression(3, p, r"\bdog\b~none")
        .add_expression(4, p, "bird~ignore")
        .build()
        .unwrap();
    let group = &matcher.general().groups[0];
    let masks = group.view_masks().unwrap();
    assert!(masks.direct_positions);
    let text = "xCat DOG CAT";
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(group.ascii_folded);
        assert!(masks.positions(group, text, &mut [(0, 0); 64]).is_some());
    }
    let mut hits = matcher.find_all(text);
    hits.sort_by_key(|m| m.id);
    assert_eq!(
        hits.iter()
            .map(|m| (m.id, m.start, m.end))
            .collect::<Vec<_>>(),
        [(1, 1, 4), (2, 9, 12), (3, 5, 8)]
    );
}

#[test]
fn batch_pattern_membership_restarts_across_the_word_limit() {
    for count in [63, 64, 65] {
        let mut words = vec!["zebra".to_owned(), "ebra".to_owned(), "bra".to_owned()];
        for i in 3..count {
            words.push(format!("{}{i:02}", char::from(b'a' + (i % 20) as u8)));
        }
        let all = words.join(" ");
        let samples = [
            "",
            "zebra zebra",
            "ebra",
            &all,
            "ZEBRA",
            "ｚebra",
            "bra",
            "miss",
        ];
        let rows: Vec<_> = samples.into_iter().cycle().take(137).collect();
        for transform in [Transform::NONE, Transform::NORMALIZE] {
            let mut builder = Matcher::builder();
            for (id, word) in words.iter().enumerate() {
                builder = builder.add_literal(1000 + id as u32, transform, word.as_str());
            }
            let matcher = builder.build().unwrap();
            check_batch_proofs(&matcher, &rows);
        }
    }
}

#[test]
fn batch_witness_checks_late_vetoes_and_exact_counts_after_refill() {
    let m = Matcher::builder()
        .add_expression(91, Transform::NONE, "card{2,}&pin~lost")
        .add_expression(17, Transform::NORMALIZE, "card&cash~stop")
        .add_expression(63, Transform::NONE, "ard&pay~deny")
        .add_expression(88, Transform::NORMALIZE, "fee&pay~refund")
        .build()
        .unwrap();
    let long = format!("card card pin{}lost", " ".repeat(4096));
    let samples = [
        "card card pin",
        "CARD card pin",
        "CARD CASH",
        "cａrd cash",
        "card card pin cash lost STOP",
        "pay CARD",
        "card pay",
        "card pay fee",
        "card PAY FEE REFUND",
        "",
        &long,
        "unrelated",
    ];
    let rows: Vec<_> = samples.into_iter().cycle().take(137).collect();
    let group = m.general().combined_index().unwrap();
    assert!(!group.early_witness && group.aligned_masks().is_some());
    assert!(super::proof_batch(group, &rows).is_some());
    check_batch_proofs(&m, &rows);
}

#[test]
fn batch_folded_misses_cross_edits_and_tile_boundaries() {
    let p = Transform::NORMALIZE;
    let matcher = Matcher::builder()
        .add_expression(0, p, "alpha|beta")
        .add_expression(9, p, "gamma|delta|office")
        .add_literal(
            11,
            p,
            "quickbrownfoxjumpsoverthelazydogandkeepsrunningdowntheroad",
        )
        .build()
        .unwrap();
    let long = format!("{}ＡLPHA", "猫".repeat(4096));
    let crossing = format!("{}oﬃce", "x".repeat(63));
    let mixed = format!("{}oﬃce", "猫".repeat(22));
    let samples = [
        "",
        "猫",
        "bＥta",
        "AlＰ🙂ha",
        "GAMMA",
        "ＡLPHA",
        "𝕒lpha",
        "no",
        &long,
        &crossing,
        &mixed,
        "βdelta",
    ];
    let rows: Vec<_> = samples.into_iter().cycle().take(139).collect();
    let (group, _) = matcher.general().aligned_literals(&rows).unwrap();
    assert!(group.ascii_folded && group.stream_index().is_some());
    check_batch_proofs(&matcher, &rows);
}
