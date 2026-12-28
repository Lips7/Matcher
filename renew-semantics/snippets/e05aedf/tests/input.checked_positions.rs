fn checked_positions(m: &Matcher, s: &str) -> Vec<crate::Match> {
    let mut hits = m.find_all(s);
    hits.sort_by_key(|h| h.id);
    let mut ids = m.match_ids(s);
    ids.sort_unstable();
    assert!(ids.iter().copied().eq(hits.iter().map(|h| h.id)));
    assert_eq!(m.is_match(s), !ids.is_empty());
    assert_eq!(
        m.find(s),
        hits.iter().min_by_key(|h| (h.start, h.end, h.id)).copied()
    );
    match m.find_any(s) {
        Some(id) => assert!(ids.contains(&id)),
        None => assert!(ids.is_empty()),
    }
    hits
}
