use super::*;

#[test]
fn shared_prefix_ends_at_a_character_boundary() {
    assert!(shared_unicode_prefix(&["中a", "乒b"]).is_none());
}
