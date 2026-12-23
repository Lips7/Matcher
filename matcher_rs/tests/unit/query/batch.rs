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
    assert_eq!(
        matcher.batch_find_all(&docs),
        docs.map(|s| matcher.find_all(s))
    );
    assert_eq!(
        matcher.batch_match_ids(&docs),
        docs.map(|s| matcher.match_ids(s))
    );

    let many: Vec<_> = (0..150).map(|i| docs[i % docs.len()]).collect();
    let mut ids = vec![u32::MAX];
    let mut id_offsets = vec![usize::MAX];
    matcher.batch_match_ids_into(&many, &mut ids, &mut id_offsets);
    assert_eq!(id_offsets.len(), many.len() + 1);
    assert_eq!(id_offsets[0], 0);
    assert_eq!(id_offsets[many.len()], ids.len());
    for (i, doc) in many.iter().enumerate() {
        let mut actual = ids[id_offsets[i]..id_offsets[i + 1]].to_vec();
        let mut expected = matcher.match_ids(doc);
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "row {i}");
    }
    let mut results = matcher.find_all("中文");
    let mut offsets = vec![usize::MAX; 200];
    for inputs in [&many[..], &many[..9], &[]] {
        matcher.batch_find_all_into(inputs, &mut results, &mut offsets);
        assert_eq!(offsets.len(), inputs.len() + 1);
        assert_eq!(offsets[0], 0);
        assert_eq!(offsets[inputs.len()], results.len());
        for (i, doc) in inputs.iter().enumerate() {
            let positions = |hits: &[crate::Match]| {
                let mut hits: Vec<_> = hits.iter().map(|h| (h.id, h.start, h.end)).collect();
                hits.sort_unstable();
                hits
            };
            assert_eq!(
                positions(&results[offsets[i]..offsets[i + 1]]),
                positions(&matcher.find_all(doc)),
                "row {i}"
            );
        }
    }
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
