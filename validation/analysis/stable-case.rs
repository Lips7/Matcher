
#[test]
fn stable_spelling_can_finish_a_counted_veto_in_the_raw_scope() {
    let c = Compiled::build(vec![
        rule(17, Transform::NONE, "foo{2,}~stop"),
        rule(31, Transform::NORMALIZE, "foo&bar"),
    ])
    .unwrap();
    assert!(c.combined_index().unwrap().raw_words.is_empty());
    assert!(c.groups[0].local_masks().is_none());
    let pad = ".".repeat(1536);
    let mut scratch = Scratch::new();
    for (tail, result) in [
        ("STOP", ControlFlow::Break(0)),
        ("stop BAR", ControlFlow::Break(1)),
        ("stop", ControlFlow::Continue(())),
    ] {
        let text = format!("foofoo{pad}{tail}");
        assert_eq!(c.search(&text, &mut scratch, None), result);
    }
}
