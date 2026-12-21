use std::panic::{AssertUnwindSafe, catch_unwind};

use matcher_rs::{ProcessType as P, SimpleMatcher, SimpleResult, Utf8Batch};

fn ids(results: &[SimpleResult<'_>]) -> Vec<(u32, String)> {
    let mut ids: Vec<_> = results
        .iter()
        .map(|r| (r.word_id, r.word.to_string()))
        .collect();
    ids.sort_unstable();
    ids
}

fn verify(m: &SimpleMatcher, docs: &[&str]) {
    // Invalid bytes outside the selected span must not invalidate a slice.
    let mut values = vec![255];
    let mut offsets = vec![1];
    for doc in docs {
        values.extend_from_slice(doc.as_bytes());
        offsets.push(values.len() as i32);
    }
    values.push(255);
    let batch = Utf8Batch::try_new(&values, &offsets).unwrap();
    assert_eq!(batch.len(), docs.len());
    let exists = batch.is_match(m);
    let any = batch.find_match(m);
    let first = batch.find_first_match(m);
    let all = batch.process(m);
    let old_exists = m.batch_is_match(docs);
    let old_any = m.batch_find_match(docs);
    let old_first = m.batch_find_first_match(docs);
    let old_all = m.batch_process(docs);
    assert_eq!(
        (exists.len(), any.len(), first.len(), all.len()),
        (docs.len(), docs.len(), docs.len(), docs.len())
    );

    let mut flat = Vec::new();
    let mut rows = Vec::new();
    batch.process_into(m, &mut flat, &mut rows);
    assert_eq!(rows.len(), docs.len() + 1);
    assert_eq!(rows[0], 0);
    assert_eq!(*rows.last().unwrap(), flat.len());
    for (i, doc) in docs.iter().enumerate() {
        let expected = m.process(doc);
        let expected_ids = ids(&expected);
        assert_eq!(exists[i], m.is_match(doc), "row {i}");
        assert_eq!(old_exists[i], exists[i]);
        for hit in [&any[i], &old_any[i]] {
            assert_eq!(hit.is_some(), !expected.is_empty(), "row {i}");
            if let Some(hit) = hit {
                assert!(expected.contains(hit), "row {i}");
            }
        }
        assert_eq!(first[i], m.find_first_match(doc), "row {i}");
        assert_eq!(old_first[i], first[i], "row {i}");
        if let Some(hit) = &first[i] {
            assert!(doc.get(hit.start..hit.end).is_some());
        }
        assert_eq!(ids(&all[i]), expected_ids, "row {i}");
        assert_eq!(ids(&old_all[i]), expected_ids, "row {i}");
        assert_eq!(ids(&flat[rows[i]..rows[i + 1]]), expected_ids, "row {i}");
    }
    let empty = Utf8Batch::try_new(&[], &[0]).unwrap();
    empty.process_into(m, &mut flat, &mut rows);
    assert!(flat.is_empty());
    assert_eq!(rows, [0]);
    batch.process_into(m, &mut flat, &mut rows);
    assert_eq!(flat.len(), *rows.last().unwrap());
    for (i, expected) in old_all.iter().enumerate() {
        assert_eq!(ids(&flat[rows[i]..rows[i + 1]]), ids(expected));
    }
}

#[test]
fn sliced_validation_and_row_isolation() {
    for offsets in [&[-1, 0][..], &[0, 3, 2], &[0, 99], &[1, 2]] {
        assert!(Utf8Batch::try_new("猫".as_bytes(), offsets).is_none());
    }
    assert!(Utf8Batch::try_new(&[255, b'a'], &[0, 2]).is_none());
    assert!(Utf8Batch::try_new(&[255, b'a', 255], &[1, 2]).is_some());
    assert!(Utf8Batch::try_new(&[], &[]).unwrap().is_empty());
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
    let empty_offsets = [0, 0, 0];
    let offsets = [0, 0, 3];
    let empty = Utf8Batch::try_new(b"", &empty_offsets).unwrap();
    let nonempty = Utf8Batch::try_new(b"abc", &offsets).unwrap();
    m.for_each_match("abc", |_| {
        assert_eq!(empty.is_match(&m), [false, false]);
        assert!(empty.find_match(&m).iter().all(Option::is_none));
        assert!(empty.find_first_match(&m).iter().all(Option::is_none));
        assert!(empty.process(&m).iter().all(Vec::is_empty));
        assert!(catch_unwind(AssertUnwindSafe(|| nonempty.is_match(&m))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| nonempty.find_match(&m))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| nonempty.find_first_match(&m))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| nonempty.process(&m))).is_err());
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                nonempty.process_into(&m, &mut Vec::new(), &mut Vec::new());
            }))
            .is_err()
        );
        true
    });
    assert!(m.is_match("abc"));
}
