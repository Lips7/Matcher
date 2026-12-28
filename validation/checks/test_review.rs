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
fn test_matchers(all: &Matcher, singles: &[Matcher], doc: &str, rules: &[(u32, T, String)]) {
    let mut exp: Vec<_> = singles.iter().filter_map(|m| m.find(doc)).collect();
    exp.sort_by_key(|h| h.id);
    let mut got = all.find_all(doc);
    got.sort_by_key(|h| h.id);
    assert_eq!(exp, got, "doc {doc:?}, rules {rules:?}");
    assert_eq!(
        all.find(doc),
        exp.iter().copied().min_by_key(|h| (h.start, h.end, h.id)),
        "doc {doc:?}, rules {rules:?}"
    );
    assert_eq!(
        all.is_match(doc),
        !exp.is_empty(),
        "doc {doc:?}, rules {rules:?}"
    );
    assert!(
        all.find_any(doc)
            .map_or(exp.is_empty(), |id| exp.iter().any(|h| h.id == id)),
        "doc {doc:?}, rules {rules:?}"
    );
    let mut ids = all.match_ids(doc);
    ids.sort();
    assert_eq!(
        ids,
        exp.iter().map(|h| h.id).collect::<Vec<_>>(),
        "doc {doc:?}, rules {rules:?}"
    );
}
#[test]
fn test_local() {
    let mut r = R(0x79262df53753);
    let scopes = [
        T::NONE,
        T::NORMALIZE,
        T::DELETE,
        T::NORMALIZE | T::DELETE,
        T::VARIANT,
        T::NORMALIZE | T::VARIANT,
        T::DELETE | T::VARIANT,
        T::DIGIT,
        T::DIACRITIC,
        T::CONFUSABLE,
    ];
    let vals = [
        "zero", "x", "yy", "xx", "aba", "ab", "b", "zd", "z0", "gg", "ax", "a", "文", "国", "é",
        "a1", "k2", "ga", "ga0", "ga1", "f", "tm", "ff", "g0", "gc", "x0", "b3", "d2", "aa", "y0",
        "map", "tag",
    ];
    let edits = [
        "x-", "-", " ", "!", "™", "ab", "ab", "ＡＢ", "國", "國", " a ", "™", "⚑", "™", "™", "g",
        "G", "g", "g", "B", "１２", "ABC", "，，", "Ｇ", "k", "k", "X", "Z", "Ｅ", "ᴢ", "⚑",
    ];
    for cycle in 0..1800 {
        let mut rules = Vec::new();
        let mut idx = 0u32;
        let added = r.at(3);
        for i in 0..1 + added {
            let t = if i == 0 {
                scopes[cycle % 4]
            } else {
                scopes[r.at(scopes.len())]
            };
            let n = [4, 8, 12, 16, 31, 65][r.at(6)];
            let cnt = ["", "{2,}", "{3,}"][r.at(3)];
            let group = ["g", "g{2,}", "g", "g", "g"][r.at(5)];
            let veto = ["~stop", "~z", "~z", "", "~q"][r.at(5)];
            let mut words = vals;
            for j in 0..n {
                let key = if j < words.len() {
                    let at = j + r.at(words.len() - j);
                    words.swap(j, at);
                    words[j].to_owned()
                } else {
                    format!("item{j}")
                };
                rules.push((idx, t, format!("{group}&{key}{cnt}{veto}")));
                idx += 1;
            }
            if r.at(5) == 0 {
                rules.push((idx, t, r"\bxx|yy".into()));
                idx += 1;
            }
            if r.at(4) == 0 {
                for term in 0..n + 2 {
                    rules.push((idx, t, format!("a{term}")));
                    idx += 1;
                }
            }
        }
        let t = scopes[r.at(scopes.len())];
        if r.at(2) == 0 {
            rules.push((
                idx,
                t,
                ["a", "word", "xy", "zz", "ab|ba", "aa&bb~ab"][r.at(6)].into(),
            ));
        }
        for j in 0..rules.len() {
            let i = r.at(rules.len());
            let id = rules[j].0;
            rules[j].0 = rules[i].0;
            rules[i].0 = id;
        }
        let all = rules
            .iter()
            .fold(Matcher::builder(), |m, (id, t, s)| {
                m.add_expression(*id, *t, s)
            })
            .build()
            .unwrap();
        let singles: Vec<_> = rules
            .iter()
            .filter_map(|(id, t, s)| Matcher::builder().add_expression(*id, *t, s).build().ok())
            .collect();
        for j in 0..50 {
            let mut doc = String::new();
            for _ in 0..1 + r.at(38) {
                let chunk = if r.at(3) == 0 {
                    edits[r.at(edits.len())]
                } else {
                    vals[r.at(vals.len())]
                };
                for _ in 0..1 + r.at(3) {
                    doc.push_str(chunk);
                }
            }
            if j % 8 == 0 {
                doc.push_str(&" ".repeat(64));
            }
            if j == 0 && cycle % 10 == 0 {
                doc = doc.repeat(260);
            }
            if j % 7 == 1 {
                doc.push_str("st-op");
            }
            test_matchers(&all, &singles, &doc, &rules);
        }
    }
}
