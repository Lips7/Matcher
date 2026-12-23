use super::Scratch;

#[test]
fn cross_view_marks_expire_on_epoch_wrap() {
    let mut scratch = Scratch::new();
    scratch.start();
    assert!(scratch.results.is_empty());
    scratch.result(42).vetoed = true;
    assert!(scratch.is_vetoed(42));
    scratch.canonical.push(1);
    scratch.query_epoch = u32::MAX;
    scratch.start();
    assert_eq!(scratch.query_epoch, 1);
    assert!(scratch.canonical.is_empty());
    assert!(!scratch.is_vetoed(42));
    assert!(!scratch.result(42).vetoed);
}

#[test]
fn fact_limits_include_the_last_hit_and_reset_on_epoch_wrap() {
    let mut scratch = Scratch::new();
    let mut facts = Vec::new();
    let epoch = scratch.begin_facts(&mut facts, 1);
    assert!(!facts[0].already_saturated(epoch, 2));
    assert!(!facts[0].already_saturated(epoch, 2));
    assert!(facts[0].already_saturated(epoch, 2));
    scratch.fact_epoch = u32::MAX;
    let next = scratch.begin_facts(&mut facts, 1);
    assert_eq!(next, epoch);
    assert!(!facts[0].already_saturated(next, 1));
    assert!(facts[0].already_saturated(next, 1));
}
