use std::hash::{DefaultHasher, Hash, Hasher};

use matcher_rs::Matcher;

/// Fingerprint the complete public matching outcome shared by matrix modes.
pub fn fingerprint(matcher: &Matcher, text: &str) -> u64 {
    let mut hits = matcher.process(text);
    hits.sort_unstable_by_key(|hit| (hit.process_type.bits(), hit.id));
    let first = matcher.find_first_match(text);
    assert_eq!(matcher.is_match(text), !hits.is_empty());
    assert_eq!(first.is_some(), !hits.is_empty());
    if let Some(hit) = matcher.find_match(text) {
        assert!(hits.contains(&hit));
    } else {
        assert!(hits.is_empty());
    }
    let mut out = DefaultHasher::new();
    for hit in &hits {
        (hit.process_type.bits(), hit.id, hit.expression).hash(&mut out);
    }
    if let Some(hit) = first {
        assert!(hits.contains(&hit.rule));
        assert!(text.get(hit.range.clone()).is_some());
        (hit.rule.process_type.bits(), hit.rule.id, hit.range).hash(&mut out);
    }
    out.finish()
}
