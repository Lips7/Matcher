
#[test]
fn identical_guarded_conditions_share_the_folded_scan_without_crossing_scopes() {
    let matcher = |include: &[P]| {
        let mut builder = Matcher::builder();
        for i in 0..32 {
            let pipeline = if i % 2 == 0 { P::NONE } else { P::NORMALIZE };
            if include.contains(&pipeline) {
                let expression = match i % 8 {
                    0 | 1 => r"\bshared\b&value",
                    2 | 3 => r"\bshared\b~deny",
                    4 | 5 => r"\bshared\b{2,}&entry",
                    _ => r"\bshared\b&first~block",
                };
                builder = builder.add_expression(i, pipeline, expression);
            }
        }
        builder.build().unwrap()
    };
    let both = matcher(&[P::NONE, P::NORMALIZE]);
    let raw = matcher(&[P::NONE]);
    let folded = matcher(&[P::NORMALIZE]);
    assert!(both.compiled.joint_fold().is_some());
    for pad in [0, 121, 122, 123, 128, 4096] {
        for content in [
            "SHARED value",
            "shared VALUE",
            "shared deny",
            "shared DENY",
            "Ｑshared ＳＨＡＲＥＤ ＶＡＬＵＥ",
            "shared FIRST ＢＬＯＣＫ",
            "shared SHARED entry",
            "SHARED shared entry",
            "shared shared ENTRY",
            "shared shared entry",
            "shared💡VALUE",
            "shared_ value",
            "éshared value",
            "開 SHARED value",
            "shared first deny",
        ] {
            let text = format!("{}{content}{}", " ".repeat(pad), " ".repeat(260));
            let mut expected = raw.find_all(&text);
            expected.extend(folded.find_all(&text));
            expected.sort_by_key(|hit| hit.id);
            assert_eq!(checked_positions(&both, &text), expected, "{pad} {content}");
        }
    }
}
