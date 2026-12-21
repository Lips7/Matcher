use matcher_rs::Matcher;

pub fn queries(matcher: &Matcher, text: &str) {
    let mut ids = matcher.match_ids(text);
    ids.sort_unstable();
    assert!(ids.windows(2).all(|pair| pair[0] != pair[1]));
    assert_eq!(matcher.is_match(text), !ids.is_empty());
    let any = matcher.find_any(text);
    assert_eq!(any.is_some(), !ids.is_empty());
    if let Some(id) = any {
        assert!(ids.contains(&id));
    }

    let mut hits = matcher.find_all(text);
    hits.sort_unstable_by_key(|hit| hit.id);
    assert!(hits.iter().map(|hit| hit.id).eq(ids));
    assert!(
        hits.iter()
            .all(|hit| hit.start < hit.end && text.get(hit.range()).is_some())
    );
    let first = hits.into_iter().min_by_key(|hit| {
        (
            hit.start,
            hit.end,
            matcher.rule(hit.id).unwrap().transform.bits(),
            hit.id,
        )
    });
    assert_eq!(matcher.find(text), first);
}
