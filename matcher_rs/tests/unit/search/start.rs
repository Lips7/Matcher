use super::*;

#[test]
fn shared_prefix_ends_at_a_character_boundary() {
    let prefix = shared_prefix(&["key中a", "key乒b"]).unwrap();
    assert_eq!(prefix.needle(), b"key");
    assert!(shared_prefix(&["key1", "not-key", "key2"]).is_none());
    let start = Start::new(&["key中a", "key乒b"]);
    let text = format!("k{}key乒b", "x".repeat(256));
    assert_eq!(start.offset(&text), Some(257));
}

#[test]
fn shared_start_skips_long_input_and_keeps_short_input_offsets() {
    let start = Start::new(&["共享前缀词"; 1_024]);
    assert!(matches!(start, Start::Shared(_)));
    assert_eq!(start.offset("共享前缀词"), Some(0));
    let text = format!("{}共享前缀词", "x".repeat(9_000));
    assert_eq!(start.offset(&text), Some(9_000));
    assert_eq!(start.offset(&"x".repeat(9_000)), None);
}
