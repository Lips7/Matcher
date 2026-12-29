// Compare combined evidence to one-rule matchers, which cannot choose the prefix plan.
use matcher_rs::{Matcher, Transform};
fn main() {
    let words = [
        "alpha", "beta", "four", "omega", "click", "even", "exam", "example", "dawn", "abcde",
        "abcdf", "link", "spare", "zzzz", "xyzzy", "dass", "aaaa", "aaaaa", "abcd", "call", "what",
        "first", "home", "suit", "room", "cool", "mail", "rate", "safe", "seal", "links", "ab[d",
        "offer", "late", "life", "fact", "thou", "lead", "quads", "many",
    ];
    let mut docs = vec![
        String::new(),
        words.join(" "),
        words.join("").to_ascii_uppercase(),
    ];
    let mut seed = 173134659u64;
    let mut pick = |n: usize| {
        seed = seed ^ (seed << 13);
        seed = seed ^ (seed >> 7);
        seed = seed ^ (seed << 17);
        seed as usize % n
    };
    for i in 0..256 {
        for sample in [
            "abcd ABCD abcde abcd",
            "ＥＸＡＭＰＬＥ beta!",
            "abcde alpha, alpha!",
            "ßdaß AAaaAAaa",
            "🐱ßab{d?ab[d",
        ] {
            docs.push(format!("{}{sample}", "x".repeat(i)));
        }
        let mut doc = String::new();
        for _ in 0..64 {
            let word = words[pick(words.len())];
            match pick(8) {
                0 => doc.push_str(&word.to_ascii_uppercase()),
                1 => doc.push_str("、🐱ＭＡＩＬ，"),
                2 => doc.push_str("a"),
                _ => doc.push_str(word),
            }
            if pick(2) == 0 {
                doc.push(' ');
            }
        }
        docs.push(doc);
    }
    for n in [4095usize, 4096, 4097] {
        for fill in ["a", " ", "_"] {
            let mut t = String::from("exam example ");
            t.push_str(&fill.repeat(n - t.len() - 5));
            t.push_str(" late");
            docs.push(t);
        }
    }
    let rows: Vec<_> = docs.iter().map(String::as_str).collect();
    let mut hits = 0;
    for scope in 0..3 {
        for mode in 0..4 {
            let mut all = Matcher::builder();
            let mut singles = Vec::new();
            let rules: Vec<_> = words
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    let other = words[(i + 3) % words.len()];
                    let expr = match (i + mode) % 6 {
                        0 => format!(r"\b{w}\b"),
                        1 => format!("{w}{{2,}}"),
                        2 => format!("{w}|{other}&beta"),
                        3 if mode != 1 => format!("{w}~{other}"),
                        4 if mode == 3 => format!("{w}|{other}{{2,}}"),
                        _ => format!("{w}&{other}"),
                    };
                    let transform = if scope == 0 || (scope == 2 && i % 2 == 0) {
                        Transform::NONE
                    } else {
                        Transform::NORMALIZE
                    };
                    (i as u32, transform, expr)
                })
                .collect();
            for (id, transform, expr) in &rules {
                all = all.add_expression(*id, *transform, expr.as_str());
                singles.push(
                    Matcher::builder()
                        .add_expression(*id, *transform, expr.as_str())
                        .build()
                        .unwrap(),
                );
            }
            let m = all.build().unwrap();
            let batch_accepted = m.batch_is_match(&rows);
            let batch_any = m.batch_find_any(&rows);
            let batch_first = m.batch_find(&rows);
            let mut batch_all = m.batch_find_all(&rows);
            let mut batch_ids = m.batch_match_ids(&rows);
            for (i, &text) in rows.iter().enumerate() {
                let expected: Vec<_> = singles
                    .iter()
                    .filter_map(|single| single.find(text))
                    .collect();
                let winner = expected
                    .iter()
                    .min_by_key(|h| (h.start, h.end, h.id))
                    .copied();
                let ids: Vec<_> = expected.iter().map(|h| h.id).collect();
                let mut single_ids = m.match_ids(text);
                single_ids.sort_unstable();
                let mut single_all = m.find_all(text);
                single_all.sort_by_key(|h| h.id);
                batch_ids[i].sort_unstable();
                batch_all[i].sort_by_key(|h| h.id);
                assert_eq!(single_ids, ids, "ids {scope}/{mode}/{i}");
                assert_eq!(batch_ids[i], ids);
                assert_eq!(single_all, expected, "ranges {scope}/{mode}/{i}");
                assert_eq!(batch_all[i], expected);
                assert_eq!(m.find(text), winner);
                assert_eq!(batch_first[i], winner);
                assert_eq!(m.is_match(text), winner.is_some());
                assert_eq!(batch_accepted[i], winner.is_some());
                for found in [m.find_any(text), batch_any[i]] {
                    assert!(found.map_or(ids.is_empty(), |id| ids.contains(&id)));
                }
                hits += ids.len();
            }
        }
    }
    println!(
        "{} dictionary/document combinations, {hits} matches, 10 APIs verified",
        rows.len() * 12
    );
}
