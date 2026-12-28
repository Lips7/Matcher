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
