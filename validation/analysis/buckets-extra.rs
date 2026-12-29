// Adapted additions for matcher_rs/tests/unit/compiler/masked.rs against buckets.patch.
// Append inside the existing test module, which already imports Matcher and Transform.
// The normalized expressions supplied to this oracle already use normalized keys.
fn check_scoped_rules(rules: &[(u32, Transform, &str)], remapped: bool) {
    let m = rules.iter().rev().fold(Matcher::builder(), |b, &(id, tr, expr)| {
        b.add_expression(id, tr, expr)
    }).build().unwrap();
    let joined = m.compiled.combined_index().or_else(|| m.compiled.joint_fold()).unwrap();
    assert_eq!(!joined.raw_words.is_empty(), remapped);
    assert!(m.compiled.facts.joint.is_some());
    let late = format!("cat kit dog ß {}STOP", "中".repeat(4096));
    let late_raw = format!("{}stop end", "cat kit dog ß ".repeat(513));
    let rows = [
        "", "DOG CAT", "cat dog", "CAT dog", "Cat dog", "cat DOG", "cat dog STOP",
        "Cat dog stop", "stop dog", "STOP", "Ｃａｔ dog", "ＣＡＴ ＤＯＧ ＳＴＯＰ",
        "ß", "ẞ", "ss", "s", "S", "ßkit", "ßkit end", "ßkit END", "SSkit",
        "ß stop", "ß STOP", "ßend", "stopßkit", "公Ｃａｔdog", &late, &late_raw
    ];
    let batch = m.batch_match_ids(&rows);
    assert_eq!(batch.len(), rows.len());
    for (&text, mut batched) in rows.iter().zip(batch) {
        let flat = Transform::NORMALIZE.apply(text);
        let mut expected = rules.iter().filter_map(|&(id, tr, expr)| {
            let view = if tr.is_empty() { text } else { flat.as_ref() };
            satisfied(expr, view).then_some(id)
        }).collect::<Vec<_>>();
        let mut actual = m.match_ids(text);
        let mut located = m.find_all(text).into_iter().map(|hit| hit.id).collect::<Vec<_>>();
        for ids in [&mut actual, &mut located, &mut expected, &mut batched] {
            ids.sort_unstable();
        }
        assert_eq!(actual, expected, "{text}");
        assert_eq!(batched, expected, "{text}");
        assert_eq!(located, expected, "{text}");
        assert_eq!(m.is_match(text), !expected.is_empty(), "{text}");
        match m.find_any(text) {
            None => assert!(expected.is_empty(), "{text}"),
            Some(id) => assert!(expected.contains(&id), "{text}"),
        }
    }
}

#[test]
fn scoped_masks_keep_raw_vetoes_and_aliases_separate() {
    let raw = Transform::NONE;
    let norm = Transform::NORMALIZE;
    check_scoped_rules(&[
        (501, raw, "cat|kit&dog~stop"),
        (88, norm, "cat|cub&dog~stop"),
        (3, raw, "stop&dog~kit"),
        (909, norm, "stop~dog"),
        (222, raw, "cat~dog"),
    ], false);
    check_scoped_rules(&[
        (501, raw, "Cat|kit&dog~STOP"),
        (88, norm, "cat|cub&dog~stop"),
        (3, raw, "cat&dog~stop"),
        (909, norm, "stop~dog"),
        (222, raw, "STOP~dog"),
    ], true);
    check_scoped_rules(&[
        (9, raw, "ß~end"),
        (12, raw, "s~end"),
        (37, norm, "s~stop"),
        (45, norm, "ss&kit"),
    ], true);
}

#[test]
fn scoped_masks_high_bit_and_fallback() {
    for n in [64, 65] {
        let m = words(n).iter().enumerate().fold(Matcher::builder(), |builder, (i, rule)| {
            let tr = if i % 2 == 0 { Transform::NONE } else { Transform::NORMALIZE };
            builder.add_expression(i as u32 * 7 + 10, tr, rule.as_str())
        }).build().unwrap();
        assert_eq!(m.compiled.facts.joint.is_some(), n == 64);
        let high = 63 * 7 + 10;
        assert_eq!(m.match_ids("P63 Q63"), [high]);
        assert!(m.match_ids("P63 Q63 V63").is_empty());
        assert!(m.match_ids("P00 Q00").is_empty());
        let mut ids = m.match_ids("p00 q00 V00 P63 Q63");
        ids.sort_unstable();
        assert_eq!(ids, [10, high]);
        let text = format!("P63 Q63 {}V63", "a".repeat(16384));
        assert!(m.match_ids(&text).is_empty());
        assert!(!m.is_match(&text));
        assert_eq!(m.find_any(&text), None);
    }
}
