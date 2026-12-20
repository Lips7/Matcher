use std::hash::{DefaultHasher, Hash, Hasher};

use matcher_rs::SimpleMatcher;

/// Fingerprint the complete public matching outcome shared by matrix modes.
pub fn fingerprint(matcher: &SimpleMatcher, text: &str) -> u64 {
    let mut hits = matcher.process(text);
    hits.sort_unstable_by(|a, b| (a.word_id, &a.word).cmp(&(b.word_id, &b.word)));
    let mut callbacks = Vec::new();
    assert!(!matcher.for_each_match(text, |hit| {
        callbacks.push(hit);
        false
    }));
    callbacks.sort_unstable_by(|a, b| (a.word_id, &a.word).cmp(&(b.word_id, &b.word)));
    assert_eq!(callbacks, hits);
    let mut stopped_after = 0;
    let stopped = matcher.for_each_match(text, |_| {
        stopped_after += 1;
        true
    });
    assert_eq!(stopped, !hits.is_empty());
    assert_eq!(stopped_after, usize::from(!hits.is_empty()));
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
        (hit.word_id, hit.word.as_ref()).hash(&mut out);
    }
    if let Some(hit) = first {
        assert!(hits.contains(&hit.result));
        assert!(text.get(hit.start..hit.end).is_some());
        (
            hit.result.word_id,
            hit.result.word.as_ref(),
            hit.start,
            hit.end,
        )
            .hash(&mut out);
    }
    out.finish()
}
