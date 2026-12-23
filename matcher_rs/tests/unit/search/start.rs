use super::*;

#[test]
fn shared_prefix_ends_at_a_character_boundary() {
    assert!(shared_unicode_prefix(&["中a", "乒b"]).is_none());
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
