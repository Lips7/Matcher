use matcher_rs::{Matcher, Transform};

#[test]
fn raw_veto_horizons() {
    let mut cases = 0;
    for word in ["a", "aba", "针", "a针"] {
        for veto in ["aa", "ba", "b针", "终针", "针a", "a针b"] {
            let m = Matcher::builder()
                .add_expression(1, Transform::NONE, format!("{word}~{veto}"))
                .build()
                .unwrap();
            for n in 0..256 {
                let mut suffix = String::new();
                for i in 0..4 {
                    suffix.push_str(["a", "b", "针", "终"][(n >> (2 * i)) & 3]);
                }
                for prefix in ["", word, veto] {
                    let doc = format!("{}{}{}{}", prefix, "空".repeat(1400), suffix, word);
                    let expected = doc
                        .find(word)
                        .filter(|_| !doc.contains(veto))
                        .map(|start| start..start + word.len());
                    assert_eq!(m.find(&doc).map(|m| m.range()), expected);
                    assert!(
                        m.find_all(&doc)
                            .into_iter()
                            .map(|m| m.range())
                            .eq(expected.clone())
                    );
                    assert_eq!(m.is_match(&doc), expected.is_some());
                    assert_eq!(m.find_any(&doc), expected.as_ref().map(|_| 1));
                    assert!(m.match_ids(&doc).into_iter().eq(expected.map(|_| 1)));
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 18_432);
}
