#[test]
fn stable_raw_terms_only_prove_positive_witnesses() {
    let p = P::NORMALIZE | P::VARIANT;
    let m = Matcher::builder()
        .add_expression(1, p, "见")
        .add_expression(2, p, "速度")
        .add_expression(3, p, "服务~慢")
        .build()
        .unwrap();
    assert!(m.compiled.direct_majority().unwrap().stable_terms);
    for (doc, ids) in [
        ("服务慢".to_owned(), vec![]),
        ("服务慢⾒".to_owned(), vec![1]),
        ("速度⾒".to_owned(), vec![1, 2]),
        ("⾒速度".to_owned(), vec![1, 2]),
        (format!("{}速度", "ξ".repeat(63)), vec![2]),
        (format!("{}⾒", "ξ".repeat(80)), vec![1]),
    ] {
        let hits = checked_positions(&m, &doc);
        assert_eq!(hits.iter().map(|h| h.id).collect::<Vec<_>>(), ids);
    }
}
