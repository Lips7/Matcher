#![cfg(feature = "instrumentation")]

use matcher_rs::{
    Matcher, Transform,
    instrumentation::{self, reset, snapshot},
};

// These counters span Rayon workers. Keep all checks in one test process
// without other tests running concurrently.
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
    #[cfg(feature = "parallel")]
    {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        reset();
        pool.install(|| assert!(matcher.par_batch_is_match(&[text; 32]).iter().all(|&b| b)));
        let counts = snapshot();
        assert_eq!(counts["AnchorQueries"], 32);
        assert_eq!(counts["WorkerChunks"], 4);
        assert_eq!(counts["SerialFallbacks"], 0);
        reset();
        let _ = matcher.par_batch_is_match(&[text; 2]);
        assert_eq!(snapshot()["SerialFallbacks"], 1);

        let raw = Matcher::builder()
            .add_literal(1, Transform::NONE, "tag")
            .add_literal(2, Transform::NONE, "other")
            .build()
            .unwrap();
        pool.install(|| {
            reset();
            assert_eq!(raw.par_batch_find_any(&[text; 32]), [Some(1); 32]);
            assert_eq!(snapshot()["SerialFallbacks"], 1);
            reset();
            let long = "x".repeat(8192);
            assert_eq!(raw.par_batch_is_match(&[long.as_str(); 32]), [false; 32]);
            assert_eq!(snapshot()["WorkerChunks"], 4);
        });
    }
}
