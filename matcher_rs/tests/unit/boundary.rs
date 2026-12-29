use super::{EDGES, class, normalized_class};
use crate::Transform;

#[test]
fn word_edges_match_the_scalar_definition() {
    let word = |c: char| c == '_' || c.is_alphanumeric();
    for c in '\0'..=char::MAX {
        let replacement = crate::views::normalized_scalar(c);
        let left = replacement.and_then(|v| v.chars().next_back()).unwrap_or(c);
        let right = replacement.and_then(|v| v.chars().next()).unwrap_or(c);
        let flags = EDGES[c as usize];
        assert_eq!(flags & 1 != 0, word(c), "source {c:?}");
        assert_eq!(flags & 2 != 0, word(left), "left {c:?}");
        assert_eq!(flags & 4 != 0, word(right), "right {c:?}");
    }
}

#[test]
fn normalized_neighbors_match_projected_boundaries() {
    let keys: Vec<_> = ('\0'..=char::MAX)
        .filter(|&ch| crate::views::normalized_scalar(ch).is_some())
        .collect();
    for pair in keys.windows(2) {
        let left = pair[0];
        let right = pair[1];
        let input = format!("{left}x{right}");
        let folded = Transform::NORMALIZE.apply(&input);
        let original = left.len_utf8();
        let projected = Transform::NORMALIZE.apply(&left.to_string()).len();
        assert_eq!(
            normalized_class(&input, &(original..original + 1)),
            class(&folded, &(projected..projected + 1)),
            "{input:?}"
        );
    }
}
