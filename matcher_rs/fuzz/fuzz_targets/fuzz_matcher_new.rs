#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::{Matcher, Transform};

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    process_type_bits: u8,
    word_id: u32,
    pattern: String,
    haystack: String,
}

fuzz_target!(|input: FuzzInput| {
    let process_type = Transform::from_bits_truncate(input.process_type_bits);
    let Ok(matcher) = Matcher::builder()
        .add_rule(input.word_id, process_type, input.pattern)
        .build()
    else {
        return;
    };

    let found = matcher.find_any(&input.haystack);
    let matches = matcher.match_ids(&input.haystack);
    assert_eq!(matcher.is_match(&input.haystack), found.is_some());
    assert_eq!(found.is_some(), !matches.is_empty());
    if let Some(found) = found {
        assert!(matches.contains(&found));
    }

    let hits = matcher.find_all(&input.haystack);
    assert_eq!(hits.len(), matches.len());
    assert!(hits.iter().all(|h| matches.contains(&h.id) && input.haystack.get(h.range()).is_some()));
    let first = matcher.find(&input.haystack);
    assert_eq!(first.is_some(), !matches.is_empty());
    if let Some(first) = first {
        assert!(matches.contains(&first.id));
        assert!(first.start < first.end);
        assert!(first.end <= input.haystack.len());
        assert!(input.haystack.is_char_boundary(first.start));
        assert!(input.haystack.is_char_boundary(first.end));
    }
});
