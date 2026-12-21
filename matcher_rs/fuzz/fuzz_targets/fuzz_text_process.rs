#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::{Matcher, Transform};

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    process_type_bits: u8,
    text: String,
}

fuzz_target!(|input: FuzzInput| {
    let process_type = Transform::from_bits_truncate(input.process_type_bits);
    let builder = Matcher::builder()
        .add_rule(0, process_type, "hello")
        .add_rule(1, process_type, "你好")
        .add_rule(2, process_type, "cafe")
        .add_rule(3, process_type, "👍test");
    let Ok(matcher) = builder.build() else {
        return;
    };

    let found = matcher.find_any(&input.text);
    let matches = matcher.match_ids(&input.text);
    assert_eq!(matcher.is_match(&input.text), found.is_some());
    assert_eq!(found.is_some(), !matches.is_empty());
    if let Some(found) = found {
        assert!(matches.contains(&found));
    }

    let hits = matcher.find_all(&input.text);
    assert_eq!(hits.len(), matches.len());
    assert!(hits.iter().all(|h| matches.contains(&h.id) && input.text.get(h.range()).is_some()));
    let first = matcher.find(&input.text);
    assert_eq!(first.is_some(), !matches.is_empty());
    if let Some(first) = first {
        assert!(matches.contains(&first.id));
        assert!(first.start < first.end);
        assert!(first.end <= input.text.len());
        assert!(input.text.is_char_boundary(first.start));
        assert!(input.text.is_char_boundary(first.end));
    }
});
