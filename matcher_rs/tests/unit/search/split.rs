use super::alphabet_boundary;
use crate::compiler::PlainIndex;
use crate::{Matcher, Transform};

fn words() -> Vec<String> {
    let mut words: Vec<_> = ["qrstabcdefghijklmn", "efg", "abc"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    words.extend((0..160).map(|i| {
        format!(
            "{}{}",
            char::from_u32(0x5000 + i).unwrap(),
            char::from_u32(0x6000 + i % 7).unwrap()
        )
    }));
    words
}

fn matcher(words: &[String]) -> Matcher {
    words
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_literal(1000 - i as u32, Transform::NONE, word.as_str())
        })
        .build()
        .unwrap()
}

#[test]
fn split_matches_literal_search_and_batches() {
    let words = words();
    let matcher = matcher(&words);
    let rules = matcher.compiled.plain_rules().unwrap();
    let PlainIndex::Split(split) = &rules.scan else {
        panic!("expected split dictionary");
    };
    let crossing = format!("{}qrstabcdefghijklmn", "x".repeat(504));
    let unicode = format!("🙂{}!abc中{} abc", words[3], words[80]);
    let overlap = format!("{}qrstabcdefghijklmn", "x".repeat(510));
    let frequent = format!("abc{}🙂", words[12]).repeat(1024);
    assert!(
        rules
            .windows(&frequent, crate::compiler::WindowGoal::Any)
            .is_some()
    );
    assert!(split.joined.is_none());
    let late = format!("{}{}{}", "ab中".repeat(4096), words[20], words[0]);
    let burst = format!("{}{}{}", "_".repeat(8192), "abc".repeat(512), words[17]);
    let docs = [
        &late, &burst, &overlap, &frequent, "", &crossing, &unicode, "abc", "🙂", &words[40],
        "efg", &crossing, &unicode,
    ];
    let expected = |doc: &str| {
        let mut hits: Vec<_> = words
            .iter()
            .enumerate()
            .filter_map(|(i, word)| {
                doc.find(word.as_str())
                    .map(|start| (1000 - i as u32, start, start + word.len()))
            })
            .collect();
        hits.sort_unstable();
        hits
    };
    let positions = |hits: Vec<crate::Match>| {
        let mut hits: Vec<_> = hits.into_iter().map(|h| (h.id, h.start, h.end)).collect();
        hits.sort_unstable();
        hits
    };
    let first = matcher.batch_find(&docs);
    let batch = matcher.batch_find_all(&docs);
    let batch_ids = matcher.batch_match_ids(&docs);
    let batch_any = matcher.batch_find_any(&docs);
    let batch_exists = matcher.batch_is_match(&docs);
    for (i, doc) in docs.iter().enumerate() {
        let hits = expected(doc);
        assert_eq!(first[i], matcher.find(doc));
        let ids: Vec<_> = hits.iter().map(|h| h.0).collect();
        let mut actual_ids = matcher.match_ids(doc);
        actual_ids.sort_unstable();
        assert_eq!(actual_ids, ids);
        assert_eq!(positions(matcher.find_all(doc)), hits);
        assert_eq!(matcher.is_match(doc), !ids.is_empty());
        assert_eq!(matcher.find_any(doc).is_some(), !ids.is_empty());
        assert!(matcher.find_any(doc).is_none_or(|id| ids.contains(&id)));
        assert_eq!(
            matcher.find(doc).map(|h| (h.id, h.start, h.end)),
            hits.iter()
                .copied()
                .min_by_key(|&(id, start, end)| (start, end, id))
        );
        assert_eq!(positions(batch[i].clone()), hits);
        let mut actual_ids = batch_ids[i].clone();
        actual_ids.sort_unstable();
        assert_eq!(actual_ids, ids);
        assert_eq!(batch_exists[i], !ids.is_empty());
        assert_eq!(batch_any[i].is_some(), !ids.is_empty());
        if let Some(id) = batch_any[i] {
            assert!(ids.contains(&id));
        }
    }
}

#[test]
fn mixed_alphabet_word_rejects_split() {
    // Either side of the candidate boundary can contain a crossing term.
    assert_eq!(alphabet_boundary(&["abc", "def", "中", "文"]), Some(2));
    assert_eq!(alphabet_boundary(&["abc", "def中", "文"]), None);
    let mut words = words();
    words.push("中abc".into());
    let mut sorted: Vec<_> = words.iter().map(String::as_str).collect();
    sorted.sort_unstable();
    assert!(alphabet_boundary(&sorted).is_none());
    let matcher = matcher(&words);
    assert!(matches!(
        matcher.compiled.plain_rules().unwrap().scan,
        PlainIndex::Search { .. }
    ));
    let text = "🙂中abc";
    assert!(
        matcher
            .match_ids(text)
            .contains(&(1000 - (words.len() - 1) as u32))
    );
}

#[test]
fn batch_with_only_one_short_text_in_the_tail() {
    let mut terms = words();
    terms.extend(('a'..='z').map(|ch| format!("{ch}xyz")));
    let matcher = matcher(&terms);
    assert!(matches!(
        matcher.compiled.plain_rules().unwrap().scan,
        PlainIndex::Split(_)
    ));
    let long = format!("{}abc", "x".repeat(crate::search::MIN_BLOCK_BYTES - 3));
    let mut docs = [long.as_str(); 72];
    let short = format!("{}efg", "x".repeat(long.len() - 4));
    docs[64] = &short;
    for n in [64, 71, 72] {
        let expected: Vec<_> = docs[..n].iter().map(|doc| matcher.match_ids(doc)).collect();
        assert_eq!(matcher.batch_match_ids(&docs[..n]), expected);
    }
}

#[test]
fn fragmented_runs_preserve_first_span_per_id_without_joint_table() {
    let mut words = words();
    words.extend(["alpha", "beta", "gamma", "delta"].map(str::to_owned));
    words.sort_unstable();
    let refs = words.iter().map(String::as_str).collect::<Vec<_>>();
    let split = super::SplitIndex::build(&refs, alphabet_boundary(&refs).unwrap()).unwrap();
    assert!(!split.ascii.dfa().unwrap().filtered());
    let mut packed = String::new();
    let ends: Vec<_> = words
        .iter()
        .map(|word| {
            packed.push_str(word);
            packed.len() as u32
        })
        .collect();
    let patterns = super::Patterns {
        text: &packed,
        ends: &ends,
    };
    // A short row stays on the run-by-run path. Stop in either alphabet
    // before the final run and check that offsets refer to the whole row.
    let short = format!(".{}alpha{}", words[19], words[30]);
    let alpha = words.iter().position(|word| word == "alpha").unwrap();
    let start = 1 + words[19].len();
    let expected = [(19, 1..start), (alpha, start..start + 5)];
    for stop in 1..=expected.len() {
        let mut got = Vec::new();
        let result = split.visit(patterns, &short, |id, span| {
            got.push((id, span));
            if got.len() == stop {
                std::ops::ControlFlow::Break(())
            } else {
                std::ops::ControlFlow::Continue(())
            }
        });
        assert!(result.is_break());
        assert_eq!(got, expected[..stop]);
    }

    for gap in [1, 256, 4096] {
        let text = format!(
            "{}alpha{}beta😀delta{}",
            words[19],
            words[30],
            ".".repeat(gap)
        )
        .repeat(220);
        let mut got = vec![None; words.len()];
        let _ = split.visit(patterns, &text, |id, span| {
            got[id].get_or_insert(span);
            std::ops::ControlFlow::Continue(())
        });
        for (i, word) in words.iter().enumerate() {
            assert_eq!(got[i], text.find(word).map(|pos| pos..pos + word.len()));
        }
    }
}

#[test]
fn alphabet_changes_at_every_vector_offset() {
    for start in 0..80 {
        for n in 1..25 {
            let text = format!(
                "{}{}é😀a中{}",
                "x".repeat(start),
                "字".repeat(n),
                "z".repeat(67)
            );
            let mut pos = 0;
            let mut previous = None;
            for (offset, run) in super::runs(&text) {
                assert_eq!(offset, pos);
                let ascii = run.as_bytes()[0].is_ascii();
                assert_ne!(previous, Some(ascii));
                assert!(run.bytes().all(|b| b.is_ascii() == ascii));
                pos += run.len();
                previous = Some(ascii);
            }
            assert_eq!(pos, text.len());
        }
    }
}
