    assert_eq!(plan.groups.len(), 2);
    let merged = plan.groups.iter().find(|g| g.pipeline == n).unwrap();
    assert_eq!(merged.normalization_check, Some(0));
    let original = m.compiled.groups.iter().find(|g| g.pipeline == n).unwrap();
    assert_eq!(original.normalization_check, Some(n.non_ascii_changes()));
    let retained = plan.groups.iter().find(|g| g.pipeline == keep).unwrap();
    assert_eq!(
        retained.normalization_check,
        Some(keep.non_ascii_changes() & !plan.check)
    );
    for text in [
        "ξ\u{301}ज".to_owned(),
        format!("{}ξ\u{301}ज", "ß".repeat(60)),
    ] {
