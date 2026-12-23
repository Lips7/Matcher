#![cfg(feature = "serde")]

use matcher_rs::{Match, Matcher};

#[test]
fn shared_contract() {
    for row in include_str!("fixtures/contracts.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [case, text, expected, json] = fields[..] else {
            panic!("{row}")
        };
        let result = serde_json::from_str::<Matcher>(json);
        if expected == "error" {
            assert!(result.is_err(), "{case}");
            continue;
        }
        let m = result.unwrap();
        let restored = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let expected: Vec<_> = expected
            .split(',')
            .filter(|s| *s != "-")
            .map(|item| {
                let mut parts = item.split(':');
                Match {
                    id: parts.next().unwrap().parse().unwrap(),
                    start: parts.next().unwrap().parse().unwrap(),
                    end: parts.next().unwrap().parse().unwrap(),
                }
            })
            .collect();
        for matcher in [m, restored] {
            let mut hits = matcher.find_all(text);
            hits.sort_by_key(|h| (h.start, h.end, h.id));
            assert_eq!(hits, expected, "{case}");
            assert_eq!(matcher.find(text), expected.first().copied(), "{case}");
            assert_eq!(matcher.is_match(text), !expected.is_empty(), "{case}");
            let mut ids = matcher.match_ids(text);
            ids.sort_unstable();
            let mut wanted: Vec<_> = expected.iter().map(|h| h.id).collect();
            wanted.sort_unstable();
            assert_eq!(ids, wanted, "{case}");
            assert!(
                match matcher.find_any(text) {
                    Some(id) => ids.contains(&id),
                    None => ids.is_empty(),
                },
                "{case}"
            );
            assert_eq!(matcher.batch_find(&[text]), [matcher.find(text)]);
        }
    }
}
