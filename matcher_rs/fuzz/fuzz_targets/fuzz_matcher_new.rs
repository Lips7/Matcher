#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::{Matcher, ProcessType};

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    process_type_bits: u8,
    word_id: u32,
    pattern: String,
    haystack: String,
}

fuzz_target!(|input: FuzzInput| {
    let process_type = ProcessType::from_bits_truncate(input.process_type_bits);
    let Ok(matcher) = Matcher::builder()
        .rule(process_type, input.word_id, input.pattern)
        .build()
    else {
        return;
    };

    let found = matcher.find_match(&input.haystack);
    let matches = matcher.process(&input.haystack);
    assert_eq!(matcher.is_match(&input.haystack), found.is_some());
    assert_eq!(found.is_some(), !matches.is_empty());
    if let Some(found) = found {
        assert!(matches.contains(&found));
    }

    let first = matcher.find_first_match(&input.haystack);
    assert_eq!(first.is_some(), !matches.is_empty());
    if let Some(first) = first {
        assert!(matches.contains(&first.rule));
        assert!(first.range.start < first.range.end);
        assert!(first.range.end <= input.haystack.len());
        assert!(input.haystack.is_char_boundary(first.range.start));
        assert!(input.haystack.is_char_boundary(first.range.end));
    }
});
