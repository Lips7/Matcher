use matcher_rs::{Matcher, RuleId, Transform as P};

fn ids(results: &[RuleId]) -> Vec<RuleId> {
    let mut ids = results.to_vec();
    ids.sort_unstable();
    ids
}

fn verify(m: &Matcher, docs: &[&str]) {
    let mut flat = Vec::new();
    let mut rows = Vec::new();
    let mut positions = Vec::new();
    for input in [docs, &[], docs] {
        m.batch_find_all_into(input, &mut positions, &mut rows);
        assert_eq!(rows.len(), input.len() + 1);
        assert_eq!(rows[0], 0);
        assert_eq!(rows.last(), Some(&positions.len()));
        for (i, doc) in input.iter().enumerate() {
            assert_eq!(positions[rows[i]..rows[i + 1]], m.find_all(doc));
            let mut found: Vec<_> = m.find_all(doc).iter().map(|h| h.id).collect();
            found.sort_unstable();
            assert_eq!(found, ids(&m.match_ids(doc)));
        }
        m.batch_match_ids_into(input, &mut flat, &mut rows);
        assert_eq!(rows.len(), input.len() + 1);
        assert_eq!(rows[0], 0);
        assert_eq!(rows.last(), Some(&flat.len()));
        for (i, doc) in input.iter().enumerate() {
            assert_eq!(
                ids(&flat[rows[i]..rows[i + 1]]),
                ids(&m.match_ids(doc)),
                "row {i}"
            );
        }
    }
}

#[test]
fn row_isolation() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, "abc")
        .add_expression(2, P::NONE, "猫犬")
        .build()
        .unwrap();
    verify(&m, &["", "ab", "", "c", "猫", "犬", "abc", "abc", ""]);
    verify(&m, &[]);
}

#[test]
fn transformed_rules_and_positions() {
    let m = Matcher::builder()
        .add_expression(1, P::DELETE | P::NORMALIZE, "ab&cd|ef~veto")
        .add_expression(2, P::NORMALIZE, "aa{2,}&bad{0,1}")
        .add_expression(7, P::NONE, "ab")
        .add_expression(10, P::NORMALIZE, "ab")
        .add_expression(8, P::NORMALIZE, "ae")
        .add_expression(9, P::NONE, r"\bcat\b")
        .build()
        .unwrap();
    verify(
        &m,
        &[
            "",
            "a-b c-d",
            "a-b c-d veto",
            "aaaa bad",
            "aaaa bad bad",
            "🙂Æ AB",
            "ab",
            "cat",
            "cats",
            "中cat!",
            "a",
            "b",
            "cd",
        ],
    );
}

#[test]
fn mixed_lengths_and_lane_refills() {
    let mut b = Matcher::builder();
    for i in 0..256 {
        b = b.add_expression(i, P::NONE, format!("P{i:03}"));
    }
    let m = b
        .add_expression(300, P::NONE, "中文")
        .add_expression(301, P::NONE, "文")
        .build()
        .unwrap();
    let late = format!("{}中文P255", "~".repeat(8192));
    let dense = "中文P001P002P003P004P005P006P007P008P009P001".repeat(64);
    let pattern = [
        "", "P0", "01", "P001", "中文", &late, "nothing", &dense, "文",
    ];
    let docs: Vec<_> = pattern.into_iter().cycle().take(137).collect();
    for n in [7, 8, 9, 16, 17, 32, 33, 65, 137] {
        verify(&m, &docs[..n]);
    }
}

#[test]
fn single_into_replaces_existing_results_even_for_empty_input() {
    let matcher = matcher_rs::Matcher::builder()
        .add_expression(1, matcher_rs::Transform::NONE, "cat")
        .add_expression(2, matcher_rs::Transform::NONE, "dog")
        .build()
        .unwrap();
    let mut ids = vec![99];
    let mut hits = matcher.find_all("dog");
    matcher.match_ids_into("cat", &mut ids);
    matcher.find_all_into("cat", &mut hits);
    assert_eq!(ids, [1]);
    assert_eq!(hits, matcher.find_all("cat"));
    matcher.match_ids_into("", &mut ids);
    matcher.find_all_into("", &mut hits);
    assert!(ids.is_empty());
    assert!(hits.is_empty());
}
