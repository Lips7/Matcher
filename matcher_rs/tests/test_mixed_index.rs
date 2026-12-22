//! Differential coverage for an over-budget mixed dictionary, including
//! ASCII before the first non-ASCII scalar and independent batch lanes.
use matcher_rs::{Matcher, RuleId, Transform};

fn keys(hits: &[RuleId]) -> Vec<RuleId> {
    let mut values = hits.to_vec();
    values.sort_unstable();
    values
}

#[test]
fn mixed_literals_agree_with_substring_model() {
    let mut words = ["a", "ab", "abc", "b", "c", "d"]
        .map(str::to_owned)
        .to_vec();
    for i in 0..4096 {
        let first = char::from_u32(0x4e00 + i * 5).unwrap();
        words.push(format!("word{i:04}"));
        words.push(format!("{first}词语"));
    }
    let matcher = words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |builder, (id, word)| {
            builder.add_expression(id as u32, Transform::NONE, word)
        })
        .build()
        .unwrap();
    let seam = format!("{}😀{} abc", "界".repeat(1365), words.last().unwrap());
    let inputs = [
        "",
        "xyz",
        "word4095",
        "abc😀一词语",
        "一词语",
        "ab",
        "c",
        &seam,
    ];
    for text in inputs {
        let mut expected = Vec::new();
        let mut first = None;
        for (id, word) in words.iter().enumerate() {
            if let Some(start) = text.find(word) {
                expected.push(id as u32);
                let hit = (start, start + word.len(), id as u32);
                first = Some(first.map_or(hit, |prior| hit.min(prior)));
            }
        }
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(keys(&matcher.match_ids(text)), expected);
        assert_eq!(matcher.find(text).map(|h| (h.start, h.end, h.id)), first);
        let any = matcher.find_any(text);
        assert_eq!(any.is_some(), first.is_some());
        if let Some(hit) = any {
            assert!(expected.contains(&hit));
        }
        let mut output = matcher.match_ids("a");
        matcher.match_ids_into(text, &mut output);
        assert_eq!(output[0], 0);
        assert_eq!(keys(&output[1..]), expected);
        let mut positions = matcher.find_all(text);
        positions.sort_unstable_by_key(|m| m.id);
        assert_eq!(positions.iter().map(|m| m.id).collect::<Vec<_>>(), expected);
        for hit in positions {
            let word = &words[hit.id as usize];
            assert_eq!(&text[hit.range()], word);
            assert_eq!(text.find(word), Some(hit.start));
        }
    }
    let docs = inputs.repeat(4);
    let expected: Vec<_> = docs.iter().map(|t| keys(&matcher.match_ids(t))).collect();
    let check = |batch: Vec<Vec<RuleId>>| {
        assert_eq!(batch.iter().map(|v| keys(v)).collect::<Vec<_>>(), expected);
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| check(matcher.batch_match_ids(&docs)));
        }
    });
    #[cfg(feature = "parallel")]
    {
        check(matcher.par_batch_match_ids(&docs));
        assert_eq!(
            matcher.par_batch_is_match(&docs),
            matcher.batch_is_match(&docs)
        );
        assert_eq!(matcher.par_batch_find(&docs), matcher.batch_find(&docs));
    }
}
