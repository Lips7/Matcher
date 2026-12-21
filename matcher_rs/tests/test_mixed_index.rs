//! Differential coverage for an over-budget mixed dictionary, including
//! ASCII before the first non-ASCII scalar and independent batch lanes.
use matcher_rs::{ProcessType, SimpleMatcher, SimpleResult};

fn keys(hits: &[SimpleResult<'_>]) -> Vec<(u32, String)> {
    let mut values: Vec<_> = hits
        .iter()
        .map(|hit| (hit.word_id, hit.word.to_string()))
        .collect();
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
        .fold(SimpleMatcher::builder(), |builder, (id, word)| {
            builder.add_word(ProcessType::NONE, id as u32, word)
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
                expected.push((id as u32, word.clone()));
                let hit = (start, start + word.len(), id as u32);
                first = Some(first.map_or(hit, |prior| hit.min(prior)));
            }
        }
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(keys(&matcher.process(text)), expected);
        assert_eq!(
            matcher
                .find_first_match(text)
                .map(|h| (h.start, h.end, h.result.word_id)),
            first
        );
        let any = matcher.find_match(text);
        assert_eq!(any.is_some(), first.is_some());
        if let Some(hit) = any {
            assert!(expected.contains(&(hit.word_id, hit.word.into_owned())));
        }
        let mut output = matcher.process("a");
        matcher.process_into(text, &mut output);
        assert_eq!(output[0].word_id, 0);
        assert_eq!(keys(&output[1..]), expected);
        let mut calls = 0;
        let stopped = matcher.for_each_match(text, |hit| {
            calls += 1;
            assert!(expected.contains(&(hit.word_id, hit.word.into_owned())));
            true
        });
        assert_eq!(calls, usize::from(first.is_some()));
        assert_eq!(stopped, first.is_some());
    }
    let docs = inputs.repeat(4);
    let expected: Vec<_> = docs.iter().map(|t| keys(&matcher.process(t))).collect();
    let check = |batch: Vec<Vec<SimpleResult<'_>>>| {
        assert_eq!(batch.iter().map(|v| keys(v)).collect::<Vec<_>>(), expected);
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| check(matcher.batch_process(&docs)));
        }
    });
    #[cfg(feature = "parallel")]
    {
        check(matcher.par_batch_process(&docs));
        assert_eq!(
            matcher.par_batch_is_match(&docs),
            matcher.batch_is_match(&docs)
        );
        assert_eq!(
            matcher.par_batch_find_first_match(&docs),
            matcher.batch_find_first_match(&docs)
        );
    }
}
