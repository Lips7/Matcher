
#[test]
fn joint_witness_windows_count_crossing_hits_once_and_keep_guards() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, r"\bword\b{2,}&tail")
        .add_expression(2, P::NORMALIZE, r"\bdass\b{2,}&target")
        .add_expression(3, P::NORMALIZE, "s{3,}&peak")
        .add_expression(4, P::NORMALIZE, r"\bpermit\b~stop")
        .build()
        .unwrap();
    assert!(m.compiled.joint_fold().is_some());
    for pad in 111..132 {
        for (middle, end, expected) in [
            ("word", "tail", None),
            ("word", "tail word", Some(1)),
            ("word", "tail WORD", None),
            ("_word", "tail word", None),
            ("word_", "tail word", None),
            ("開word", "tail word", None),
            ("daß", "target", None),
            ("daß", "TARGET ＤＡＳＳ", Some(2)),
            ("ＤＡＳＳ", "TARGET daß", Some(2)),
            ("ＤＡＳＳx", "TARGET daß", None),
            ("ß", "peak", None),
            ("ß", "peak S", Some(3)),
            ("permit", "ＳＴＯＰ", None),
            ("permit", "", Some(4)),
        ] {
            let text = format!("{}{middle}{}{end}", " ".repeat(pad), " ".repeat(2048));
            assert_eq!(m.find_any(&text), expected, "{pad} {middle} {end}");
            assert_eq!(m.is_match(&text), expected.is_some());
            assert_eq!(m.match_ids(&text), expected.into_iter().collect::<Vec<_>>());
        }
    }
}
