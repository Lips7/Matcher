use std::hash::{DefaultHasher, Hash, Hasher};

use matcher_rs::Matcher;

/// Fingerprint the complete matching outcome.
pub fn fingerprint(matcher: &Matcher, text: &str) -> u64 {
    let mut hits = matcher.match_ids(text);
    hits.sort_unstable();
    let mut proofs = matcher.find_all(text);
    proofs.sort_unstable_by_key(|hit| hit.id);
    assert_eq!(proofs.iter().map(|hit| hit.id).collect::<Vec<_>>(), hits);
    let first = matcher.find(text);
    assert_eq!(matcher.is_match(text), !hits.is_empty());
    assert_eq!(first.is_some(), !hits.is_empty());
    if let Some(hit) = matcher.find_any(text) {
        assert!(hits.contains(&hit));
    } else {
        assert!(hits.is_empty());
    }
    let mut out = DefaultHasher::new();
    for &id in &hits {
        (id, matcher.rule(id).unwrap().expression).hash(&mut out);
    }
    for hit in &proofs {
        assert!(text.get(hit.start..hit.end).is_some());
    }
    if let Some(hit) = first {
        assert!(hits.contains(&hit.id));
        (
            hit.id,
            matcher.rule(hit.id).unwrap().expression,
            hit.start,
            hit.end,
        )
            .hash(&mut out);
    }
    out.finish()
}
