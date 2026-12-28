use matcher_rs::{Matcher, Transform as T};
struct R(u64);
impl R {
    fn at(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
}
#[test]
fn maps_and_fallback() {
    let mut r = R(0x324eb215);
    let abc = "abcdef0123456789xyzé𐍈中".chars().collect::<Vec<_>>();
    for k in 0..1500 {
        let mut words = vec![
            "%a1", "%a1!", "!!a", "!!a\0", "!!az", "!!aa", "!!a!", "!!A", "!a!", "??a", "??a?",
            "界", "💡", "aaaaaa",
        ]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
        let n = [17, 32, 64, 65, 97, 128, 191, 192, 193, 255, 512][r.at(11)];
        while words.len() < n {
            let w = (0..3 + r.at(30))
                .map(|_| abc[r.at(if k % 3 == 0 { 18 } else { abc.len() })])
                .collect::<String>();
            if w.len() <= 64 && !words.contains(&w) {
                words.push(w);
            }
        }
        let m = words
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |m, (i, w)| {
                m.add_literal((1000 - i) as u32, T::NONE, w)
            })
            .build()
            .unwrap();
        let mut batch = vec![
            String::new(),
            "!!a".into(),
            "!!a\0".into(),
            "!!a💡".into(),
            "??a?".into(),
            "!!a!".into(),
            "!!aa".into(),
        ];
        for j in 0..48 {
            let mut doc = if j >= 28 {
                "界".repeat(27 + r.at(10))
            } else {
                "_".repeat(r.at(94))
            };
            for _ in 0..r.at(9) {
                if r.at(2) == 0 {
                    doc.push_str(&words[r.at(12)]);
                } else {
                    doc.push_str(&words[r.at(words.len())]);
                }
                if r.at(3) == 0 {
                    doc.push_str(&"𐍈".repeat(20));
                }
            }
            if j >= 38 {
                doc.push_str(&"a".repeat(300));
                doc.push_str(&words[r.at(words.len())]);
            }
            if j == 40 && k % 3 == 0 {
                doc = doc.repeat(22);
            }
            batch.push(doc);
        }
        let refs = batch.iter().map(|x| x.as_str()).collect::<Vec<_>>();
        let mut got = m.batch_find_all(&refs);
        let mut ids = m.batch_match_ids(&refs);
        let any = m.batch_find_any(&refs);
        let first = m.batch_find(&refs);
        let yn = m.batch_is_match(&refs);
        for (i, doc) in refs.iter().enumerate() {
            let mut exp = words
                .iter()
                .enumerate()
                .filter_map(|(idx, w)| {
                    let start = doc.find(w)?;
                    Some(matcher_rs::Match {
                        start,
                        end: start + w.len(),
                        id: (1000 - idx) as u32,
                    })
                })
                .collect::<Vec<_>>();
            exp.sort_by_key(|m| m.id);
            let mut hits = m.find_all(doc);
            hits.sort_by_key(|m| m.id);
            assert_eq!(hits, exp, "{k} {i}");
            got[i].sort_by_key(|m| m.id);
            assert_eq!(got[i], exp, "{k} {i}");
            ids[i].sort_unstable();
            let mut single = m.match_ids(doc);
            single.sort_unstable();
            assert_eq!(single, ids[i], "{k} {i}");
            assert_eq!(
                single,
                exp.iter().map(|m| m.id).collect::<Vec<_>>(),
                "{k} {i}"
            );
            assert!(any[i].map_or(exp.is_empty(), |id| single.contains(&id)));
            assert!(
                m.find_any(doc)
                    .map_or(exp.is_empty(), |id| single.contains(&id))
            );
            assert_eq!(yn[i], !exp.is_empty());
            assert_eq!(m.is_match(doc), !exp.is_empty());
            let expected = exp.iter().copied().min_by_key(|m| (m.start, m.end, m.id));
            assert_eq!(first[i], expected, "{k} {i}");
            assert_eq!(m.find(doc), expected, "{k} {i}");
        }
    }
}
