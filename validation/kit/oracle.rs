// Compare a mixed matcher with the union of the two independent scopes.
use matcher_rs::{Matcher, Transform};
use std::path::Path;

fn main() {
    let mut total = 0;
    let mut fixtures = 0;
    for d in std::env::args().skip(1) {
        let root = Path::new(&d).join("external");
        let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap();
        for line in read("index.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let key = fields[0];
            if fields[1] != "mixed" {
                continue;
            }
            let rules = read(&format!("{key}.rules"));
            let build = |mask: u8| {
                let mut b = Matcher::builder();
                for (i, word) in rules.lines().enumerate() {
                    if mask & (1 << (i % 2)) == 0 {
                        continue;
                    }
                    let t = if i % 2 == 0 {
                        Transform::NONE
                    } else {
                        Transform::NORMALIZE
                    };
                    b = b.add_expression(i as u32, t, word);
                }
                b.build().unwrap()
            };
            let (raw, folded, joined) = (build(1), build(2), build(3));
            let input = read(&format!("{key}.docs"));
            let docs: Vec<_> = input.lines().collect();
            let yes = joined.batch_is_match(&docs);
            let any = joined.batch_find_any(&docs);
            let first = joined.batch_find(&docs);
            let mut ids = joined.batch_match_ids(&docs);
            let mut all = joined.batch_find_all(&docs);
            let mut expected_rows = 0;
            for (j, text) in docs.iter().enumerate() {
                let mut expected = raw.find_all(text);
                expected.extend(folded.find_all(text));
                expected.sort_by_key(|m| m.id);
                let expected_ids: Vec<_> = expected.iter().map(|m| m.id).collect();
                let expected_first = expected
                    .iter()
                    .min_by_key(|m| (m.start, m.end, m.id))
                    .copied();
                let mut actual = joined.find_all(text);
                let mut actual_ids = joined.match_ids(text);
                actual.sort_by_key(|m| m.id);
                actual_ids.sort_unstable();
                all[j].sort_by_key(|m| m.id);
                ids[j].sort_unstable();
                for answer in [joined.is_match(text), yes[j]] {
                    assert_eq!(answer, !expected.is_empty(), "{key} doc {j}");
                }
                for answer in [joined.find_any(text), any[j]] {
                    assert!(
                        answer.map_or(expected.is_empty(), |id| expected_ids.contains(&id)),
                        "{key} doc {j}"
                    );
                }
                for answer in [joined.find(text), first[j]] {
                    assert_eq!(answer, expected_first, "{key} doc {j}");
                }
                assert_eq!(actual_ids, expected_ids, "{key} doc {j}");
                assert_eq!(ids[j], expected_ids, "{key} doc {j}");
                assert_eq!(actual, expected, "{key} doc {j}");
                assert_eq!(all[j], expected, "{key} doc {j}");
                expected_rows += 1;
            }
            assert_eq!(expected_rows, fields[2].parse::<usize>().unwrap());
            fixtures += 1;
            total += expected_rows;
        }
        println!("{d}: cumulative {fixtures} fixtures, {total} documents, 10 contracts");
    }
}
