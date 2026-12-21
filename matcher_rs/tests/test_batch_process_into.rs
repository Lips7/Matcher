use std::panic::{AssertUnwindSafe, catch_unwind};

use matcher_rs::{ProcessType as P, SimpleMatcher, SimpleResult};

fn ids(results: &[SimpleResult<'_>]) -> Vec<(u32, String)> {
    let mut ids: Vec<_> = results
        .iter()
        .map(|r| (r.word_id, r.word.to_string()))
        .collect();
    ids.sort_unstable();
    ids
}

fn verify(m: &SimpleMatcher, docs: &[&str]) {
    let mut flat = Vec::new();
    let mut rows = Vec::new();
    for input in [docs, &[], docs] {
        m.batch_process_into(input, &mut flat, &mut rows);
        assert_eq!(rows.len(), input.len() + 1);
        assert_eq!(rows[0], 0);
        assert_eq!(rows.last(), Some(&flat.len()));
        for (i, doc) in input.iter().enumerate() {
            assert_eq!(
                ids(&flat[rows[i]..rows[i + 1]]),
                ids(&m.process(doc)),
                "row {i}"
            );
        }
    }
}

#[test]
fn row_isolation() {
    let m = SimpleMatcher::builder()
        .add_word(P::NONE, 1, "abc")
        .add_word(P::NONE, 2, "猫犬")
        .build()
        .unwrap();
    verify(&m, &["", "ab", "", "c", "猫", "犬", "abc", "abc", ""]);
    verify(&m, &[]);
}

#[test]
fn transformed_rules_and_positions() {
    let m = SimpleMatcher::builder()
        .add_word(P::DELETE | P::NORMALIZE, 1, "ab&cd|ef~veto")
        .add_word(P::NORMALIZE, 2, "aa&aa~bad~bad")
        .add_word(P::NONE, 7, "ab")
        .add_word(P::NORMALIZE, 7, "ab")
        .add_word(P::NORMALIZE, 8, "ae")
        .add_word(P::NONE, 9, r"\bcat\b")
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
    let mut b = SimpleMatcher::builder();
    for i in 0..256 {
        b = b.add_word(P::NONE, i, format!("P{i:03}"));
    }
    let m = b
        .add_word(P::NONE, 300, "中文")
        .add_word(P::NONE, 301, "文")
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
fn callback_reentry_respects_empty_rows() {
    let m = SimpleMatcher::builder()
        .add_word(P::NONE, 1, "abc")
        .build()
        .unwrap();
    let mut flat = Vec::new();
    let mut rows = Vec::new();
    m.for_each_match("abc", |_| {
        m.batch_process_into(&["", ""], &mut flat, &mut rows);
        assert_eq!(rows, [0, 0, 0]);
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                m.batch_process_into(&["", "abc"], &mut flat, &mut rows);
            }))
            .is_err()
        );
        assert_eq!(rows, [0, 0, 0]);
        true
    });
    assert!(m.is_match("abc"));
}
