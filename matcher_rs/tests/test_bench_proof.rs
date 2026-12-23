#[path = "../benches/common/dictionary.rs"]
mod dictionary;
#[path = "../benches/corpus/proof.rs"]
mod proof;

use dictionary::Dictionary;
use matcher_rs::{RuleKind, Transform};

#[test]
fn comparison_includes_unmatched_rules_and_input_order() {
    let rules = [
        (Transform::NONE, 1, "cat".into()),
        (Transform::NONE, 2, "dog".into()),
    ];
    let fingerprint = |rules: &[_], text| {
        let dictionary = Dictionary {
            kind: RuleKind::Literal,
            rules,
        };
        let matcher = dictionary.build();
        let stats = proof::validate(&matcher, &[text]);
        stats.comparison(dictionary.verify(&matcher))
    };
    for text in ["miss", "cat"] {
        let original = fingerprint(&rules, text);
        assert_ne!(original, fingerprint(&rules[..1], text));
        assert_ne!(
            original,
            fingerprint(&[rules[1].clone(), rules[0].clone()], text)
        );
    }
}
