// Brute-force one substring per public word. Derive both normalized
// operands from the checked-in character map, without the query engine.
use matcher_rs::{Match, Matcher, Transform};
use std::{collections::HashMap, fs, path::PathBuf};
type Hit = (usize, usize, u32);
fn triple(m: Match) -> Hit {
    (m.start, m.end, m.id)
}
fn folded(s: &str, map: &HashMap<char, &str>) -> (String, Vec<(usize, usize)>) {
    let mut result = String::new();
    let mut source = Vec::new();
    for (at, c) in s.char_indices() {
        if let Some(t) = map.get(&c) {
            result.push_str(t)
        } else {
            result.push(c)
        }
        source.resize(result.len(), (at, at + c.len_utf8()));
    }
    (result, source)
}
fn main() {
    let mut args = std::env::args().skip(1);
    let chars = fs::read_to_string(args.next().unwrap()).unwrap();
    let mut map = HashMap::new();
    for line in chars.lines().filter(|s| !s.is_empty()) {
        let (key, out) = line.split_once('\t').unwrap();
        assert_eq!(key.chars().count(), 1);
        assert!(!out.is_empty() && map.insert(key.chars().next().unwrap(), out).is_none());
    }
    let d = PathBuf::from(args.next().unwrap());
    let read = |p: &str| fs::read_to_string(d.join(p)).unwrap();
    println!("name\tvariant\trows\thits\tids\tfirst_start_bytes\tdifferent_bytes\tchanged_rows");
    for line in read("index.tsv").lines() {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let variant = fields.next().unwrap();
        let words = read(&format!("{name}.rules"));
        let lines = read(&format!("{name}.docs"));
        let docs: Vec<_> = lines.lines().collect();
        let mut b = Matcher::builder();
        let mut terms = Vec::new();
        for (i, word) in words.lines().enumerate() {
            let norm = variant == "normalize" || (variant == "mixed" && i % 2 == 1);
            let t = if norm {
                Transform::NORMALIZE
            } else {
                Transform::NONE
            };
            let id = i as u32;
            b = if matches!(variant, "literal" | "normalize") {
                b.add_literal(id, t, word)
            } else {
                b.add_expression(id, t, word)
            };
            terms.push((
                id,
                norm,
                if norm {
                    folded(word, &map).0
                } else {
                    word.to_owned()
                },
            ));
        }
        let m = b.build().unwrap();
        let ba = m.batch_find_all(&docs);
        let bi = m.batch_match_ids(&docs);
        let bf = m.batch_find(&docs);
        let bw = m.batch_is_match(&docs);
        let by = m.batch_find_any(&docs);
        let (mut hits, mut total, mut starts, mut different, mut changed) = (0, 0, 0, 0, 0);
        for (j, &s) in docs.iter().enumerate() {
            let (lower, offset) = folded(s, &map);
            different += usize::from(lower.len() != s.len());
            changed += usize::from(lower != s);
            let expected: Vec<Hit> = terms
                .iter()
                .filter_map(|(id, norm, k)| {
                    let start = if *norm { lower.as_str() } else { s }.find(k.as_str())?;
                    Some(if *norm {
                        (offset[start].0, offset[start + k.len() - 1].1, *id)
                    } else {
                        (start, start + k.len(), *id)
                    })
                })
                .collect();
            let first = expected.iter().copied().min();
            let ids: Vec<_> = expected.iter().map(|x| x.2).collect();
            let yes = first.is_some();
            hits += usize::from(yes);
            total += ids.len();
            starts += first.map_or(0, |h| h.0);
            assert_eq!([m.is_match(s), bw[j]], [yes; 2], "{name} row {j}");
            for any in [m.find_any(s), by[j]] {
                assert!(any.map_or(!yes, |id| ids.contains(&id)), "{name} row {j}")
            }
            assert_eq!(
                [m.find(s).map(triple), bf[j].map(triple)],
                [first; 2],
                "{name} row {j}"
            );
            for mut actual in [m.match_ids(s), bi[j].clone()] {
                actual.sort_unstable();
                assert_eq!(actual, ids, "{name} row {j}")
            }
            for all in [m.find_all(s), ba[j].clone()] {
                let mut actual: Vec<_> = all.into_iter().map(triple).collect();
                actual.sort_unstable_by_key(|x| x.2);
                assert_eq!(actual, expected, "{name} row {j}")
            }
        }
        println!(
            "{name}\t{variant}\t{}\t{hits}\t{total}\t{starts}\t{different}\t{changed}",
            docs.len()
        );
    }
}
