#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::{Matcher, ProcessType};

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    process_type_bits: u8,
    text: String,
}

fuzz_target!(|input: FuzzInput| {
    let process_type = ProcessType::from_bits_truncate(input.process_type_bits);
    let builder = Matcher::builder()
        .rule(process_type, 0, "hello")
        .rule(process_type, 1, "你好")
        .rule(process_type, 2, "cafe")
        .rule(process_type, 3, "👍test");
    let Ok(matcher) = builder.build() else {
        return;
    };

    let found = matcher.find_match(&input.text);
    let matches = matcher.process(&input.text);
    assert_eq!(matcher.is_match(&input.text), found.is_some());
    assert_eq!(found.is_some(), !matches.is_empty());
    if let Some(found) = found {
        assert!(matches.contains(&found));
    }

    let first = matcher.find_first_match(&input.text);
    assert_eq!(first.is_some(), !matches.is_empty());
    if let Some(first) = first {
        assert!(matches.contains(&first.rule));
        assert!(first.range.start < first.range.end);
        assert!(first.range.end <= input.text.len());
        assert!(input.text.is_char_boundary(first.range.start));
        assert!(input.text.is_char_boundary(first.range.end));
    }
});
