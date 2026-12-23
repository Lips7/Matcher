#![cfg(feature = "instrumentation")]

use matcher_rs::{
    Matcher, Transform,
    instrumentation::{self, reset, snapshot},
};

#[test]
fn counts_only_the_requested_pass() {
    let matcher = (0..128)
        .fold(Matcher::builder(), |builder, i| {
            builder.add_expression(i, Transform::NONE, format!("common&tag{i:03}~blocked"))
        })
        .build()
        .unwrap();
    assert_eq!(instrumentation::plan(&matcher).evaluation, "anchored");
    let text = "common tag001 tag002";
    reset();
    assert!(matcher.is_match(text));
    let counts = snapshot();
    assert_eq!(counts["AnchorNominations"], 2);
    assert_eq!(counts["AnchorChecks"], 1);
    assert_eq!(counts["AnchorAccepted"], 1);
    assert_eq!(counts["OverlapInputBytes"], text.len());
    assert_eq!(counts["OverlapHits"], 3);
    reset();
    assert!(snapshot().values().all(|&n| n == 0));
    assert!(matcher.match_ids("common tag001 blocked").is_empty());
    assert_eq!(snapshot()["AnchorVetoes"], 1);
    assert_eq!(snapshot()["AnchorAccepted"], 0);
    reset();
    assert_eq!(matcher.find_all(text).len(), 2);
    assert_eq!(snapshot()["AnchorChecks"], 2);
    assert_eq!(snapshot()["AnchorAccepted"], 2);
}
