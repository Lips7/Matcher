use matcher_rs::{Match, Matcher, Transform as T};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Buffers {
    ids: Vec<u32>,
    hits: Vec<Match>,
    batch_ids: Vec<Vec<u32>>,
    batch_hits: Vec<Vec<Match>>,
    dictionaries: usize,
    rows: usize,
    hits_count: usize,
}
impl Buffers {
    fn check(&mut self, m: &Matcher, docs: &[&str], mut expected: impl FnMut(&str) -> Vec<Match>) {
        self.dictionaries += 1;
        self.rows += docs.len();
        m.batch_match_ids_into(docs, &mut self.batch_ids);
        m.batch_find_all_into(docs, &mut self.batch_hits);
        assert_eq!(self.batch_ids.len(), docs.len());
        assert_eq!(self.batch_hits.len(), docs.len());
        for (j, &doc) in docs.iter().enumerate() {
            let mut need = expected(doc);
            need.sort_by_key(|hit| hit.id);
            self.hits_count += need.len();
            let ids: Vec<u32> = need.iter().map(|hit| hit.id).collect();
            m.match_ids_into(doc, &mut self.ids);
            m.find_all_into(doc, &mut self.hits);
            for row in [&mut self.hits, &mut self.batch_hits[j]] {
                row.sort_by_key(|hit| hit.id);
                assert_eq!(row, &need, "matcher {} row {}", self.dictionaries, j);
            }
            for row in [&mut self.ids, &mut self.batch_ids[j]] {
                row.sort_unstable();
                assert_eq!(row, &ids, "matcher {} row {}", self.dictionaries, j);
            }
            assert_eq!(
                m.find(doc),
                need.iter()
                    .copied()
                    .min_by_key(|hit| (hit.start, hit.end, hit.id))
            );
        }
    }
    fn summary(&self, name: &str) {
        println!(
            "{name}\t{}\t{}\t{}",
            self.dictionaries, self.rows, self.hits_count
        );
    }
}

fn masks() {
    let docs = [
        "",
        "Ａ™b ab",
        "ＡbßﬃΑ",
        "ßＦＦＩﬁ SS",
        "café CAFE cafe\u{301}",
        "壹二③④⑴",
        "汉字國国",
        "X🔥Y🔥",
        "𠀀西安 xi an",
        "xian x-i-a-n",
        "a-b c a b",
        "ffißhello",
        "ＡＡ",
        "猫，ＣＡＴ",
        "Kаb",
        "A",
        "a",
        "",
    ];
    let words = [
        "a", "A", "a", "ab", "cafe", "12", "xi", "an", "xian", "xi an", "guo", "fire", "fi",
        "sffi", "k", "cat", "ss",
    ];
    let mut out = Buffers::default();
    for t in (0..512).filter_map(|b| T::checked(b).ok()) {
        let mut b = Matcher::builder();
        let mut singles = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let id = u32::MAX - i as u32 * 57;
            b = b.add_literal(id, t, *w);
            singles.push(Matcher::builder().add_literal(id, t, *w).build().unwrap());
        }
        let m = b.build().unwrap();
        out.check(&m, &docs, |doc| {
            singles.iter().filter_map(|one| one.find(doc)).collect()
        });
    }
    assert_eq!(out.dictionaries, 384);
    out.summary("masks");
}

fn normalize(map: &HashMap<char, &str>, s: &str) -> (String, Vec<(usize, usize)>) {
    let mut dst = String::new();
    let mut offsets = Vec::new();
    for (i, c) in s.char_indices() {
        if let Some(v) = map.get(&c) {
            dst.push_str(v);
        } else {
            dst.push(c);
        }
        offsets.resize(dst.len(), (i, i + c.len_utf8()));
    }
    (dst, offsets)
}

fn verify_words(
    buf: &mut Buffers,
    map: &HashMap<char, &str>,
    words: &[(T, String)],
    docs: &[&str],
) {
    let mut b = Matcher::builder();
    let mut searches = Vec::new();
    for (i, (t, w)) in words.iter().enumerate() {
        let id = (i as u32).wrapping_mul(0xf14276af);
        b = b.add_literal(id, *t, w.as_str());
        searches.push((
            id,
            *t,
            if *t == T::NONE {
                w.clone()
            } else {
                normalize(map, w).0
            },
        ));
    }
    let m = b.build().unwrap();
    buf.check(&m, docs, |s| {
        let (norm, offsets) = normalize(map, s);
        searches
            .iter()
            .filter_map(|(id, t, w)| {
                let src = if *t == T::NONE { s } else { norm.as_str() };
                let a = src.find(w)?;
                let b = a + w.len();
                let (start, end) = if *t == T::NONE {
                    (a, b)
                } else {
                    (offsets[a].0, offsets[b - 1].1)
                };
                Some(Match {
                    id: *id,
                    start,
                    end,
                })
            })
            .collect()
    });
}

fn normalization() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let rows: Vec<_> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| line.split_once('\t').unwrap())
        .collect();
    let map: HashMap<char, &str> = rows
        .iter()
        .map(|(k, v)| (k.chars().next().unwrap(), *v))
        .collect();
    let mut buf = Buffers::default();
    let mut start = 0;
    while start < rows.len() {
        let mut keys = HashSet::new();
        let mut words = vec![
            (T::NONE, "raw-literal".into()),
            (T::NORMALIZE, "alias-literal".into()),
        ];
        let mut original = String::new();
        let mut alias = String::new();
        for &(k, v) in rows.iter().skip(start).take(40) {
            if !keys.insert(v) {
                break;
            }
            assert!(!v.is_empty());
            original.push_str(k);
            alias.push_str(v);
            words.extend([
                (T::NONE, k.into()),
                (T::NORMALIZE, k.into()),
                (T::NONE, v.into()),
            ]);
            start += 1;
        }
        let corpus = format!("{}{}{}", alias, original, alias);
        let padded = format!("{}{}", ".".repeat(127), corpus);
        verify_words(
            &mut buf,
            &map,
            &words,
            &[&alias, &corpus, "", &padded, &original],
        );
    }
    println!("normalization_keys\t{}", map.len());
    buf.summary("normalization");
    let mut buf = Buffers::default();
    let dense = "ﬃß".repeat(1900) + " FFI ffi ss";
    let edge = "x".repeat(32768 - 5) + "ﬃß";
    let over = edge.clone() + "a";
    let repeated = "a".repeat(8193) + "A";
    let docs = [
        "",
        "ﬃ",
        "ß",
        "Ａ™b ab",
        "sffi",
        "FFI",
        "FI fi",
        "ßＦＦＩ",
        &dense,
        &edge,
        &over,
        &repeated,
        "ABC",
        "",
        "dog",
        "ΟΣΘΑ",
    ];
    for width in [64, 65] {
        for same in [1, 7, 8] {
            let mut words = vec![
                (T::NONE, "A".repeat(width)),
                (T::NORMALIZE, "fi".into()),
                (T::NORMALIZE, "cat".into()),
                (T::NONE, "DOG".into()),
                (T::NONE, "SS".into()),
                (T::NONE, "A".into()),
                (T::NORMALIZE, "sffi".into()),
            ];
            for _ in 0..same {
                words.push((T::NONE, "FFI".into()));
            }
            verify_words(&mut buf, &map, &words, &docs);
        }
    }
    for (raw, norm) in [("Α", "Θ"), ("Ａ", "b"), ("a", "Θ"), ("Ａ", "Ｂ")] {
        let words = vec![
            (T::NONE, raw.into()),
            (T::NONE, raw.repeat(2)),
            (T::NORMALIZE, norm.into()),
            (T::NORMALIZE, norm.repeat(2)),
        ];
        verify_words(&mut buf, &map, &words, &docs);
    }
    buf.summary("boundaries");
}
fn main() {
    println!("group\tdictionaries\trows\thits");
    masks();
    normalization();
}
