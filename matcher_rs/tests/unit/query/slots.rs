use super::Slots;

#[test]
fn transitions_reset_only_touched_values() {
    let mut slots = Slots::<usize>::default();
    assert!(slots.is_empty());
    *slots.entry_or_default(2) = 7;
    *slots.entry_or_default(2) += 1;
    *slots.entry_or_default(0) = 3;
    assert_eq!(slots.iter().count(), 2);
    assert!(slots.drain().next().is_some());
    slots.clear();
    assert!(slots.is_empty());
    *slots.entry_or_default(4_999) = 11;
    assert!(slots.get(2).is_none());
    assert_eq!(slots.iter().collect::<Vec<_>>(), vec![(4_999, &11)]);
    slots.clear();
    assert!(slots.is_empty());
    *slots.entry_or_default(2) = 13;
    assert_eq!(slots.drain().collect::<Vec<_>>(), vec![(2, 13)]);
    slots.clear();
    assert!(slots.is_empty());
}
