use matcher_rs::{Match, Matcher, Transform as T};

const INPUT: &[(&str, &str, bool)] = &[
    ("a", "a", false),
    ("b", "b", false),
    ("c", "c", false),
    ("d", "d", false),
    ("A", "a", false),
    ("Ｂ", "b", false),
    ("雪", "雪", false),
    ("中", "中", false),
    ("ß", "ss", false),
    ("ﬃ", "ffi", false),
    ("s", "s", false),
    ("f", "f", false),
    ("i", "i", false),
    ("™", "tm", true),
    ("m", "m", false),
    ("t", "t", false),
    ("，", ",", true),
    ("!", "!", true),
    ("-", "-", true),
    (" ", " ", true),
    ("😊", "😊", true),
    ("Ａ", "a", false),
    ("ü", "ü", false),
    ("€", "€", true),
    ("①", "1", false),
];
const TERMS: &[&str] = &[
    "a", "b", "c", "d", "ab", "bc", "abc", "abcd", "cd", "sb", "ss", "s", "ssb", "a雪", "雪",
    "雪b", "b雪", "雪雪", "中雪", "中", "a中", "tm", "m", "t", "amt", "tmb", "f", "i", "fi", "ffi",
    "ffib", "fa", "fb", "fif", "1", "1b", "ü",
];
#[derive(Copy, Clone, Debug)]
struct Spec {
    compact: bool,
    id: u32,
    p: usize,
    q: Option<usize>,
    veto: Option<usize>,
    alt: Option<usize>,
}
#[derive(Default)]
struct Flat {
    buf: String,
    map: Vec<(usize, usize)>,
}
impl Flat {
    fn push(&mut self, t: &str, start: usize, end: usize) {
        self.buf.push_str(t);
        self.map.resize(self.buf.len(), (start, end));
    }
    fn get(&self, term: &str) -> Option<(usize, usize)> {
        let p = self.buf.find(term)?;
        Some((self.map[p].0, self.map[p + term.len() - 1].1))
    }
}
fn check(doc: &[usize], prefix: usize, m: &Matcher, rules: &[Spec]) {
    let mut text = "x".repeat(prefix);
    let mut raw = Flat::default();
    let mut compact = Flat::default();
    for &id in doc {
        let (orig, t, del) = INPUT[id];
        let start = text.len();
        text.push_str(orig);
        raw.push(t, start, text.len());
        if !del {
            compact.push(t, start, text.len());
        }
    }
    let hits = TERMS
        .iter()
        .map(|s| [raw.get(s), compact.get(s)])
        .collect::<Vec<_>>();
    let mut exp = vec![];
    for &spec in rules {
        let poss = |term: usize| {
            hits[term][..1 + spec.compact as usize]
                .iter()
                .copied()
                .flatten()
        };
        if spec.veto.is_some_and(|v| poss(v).next().is_some()) {
            continue;
        }
        let mut best = None;
        for a in poss(spec.p).chain(spec.alt.into_iter().flat_map(poss)) {
            for b in spec
                .q
                .into_iter()
                .flat_map(poss)
                .chain(spec.q.is_none().then_some(a))
            {
                let hit = (a.0.min(b.0), a.1.max(b.1));
                best = Some(best.map_or(hit, |x: (usize, usize)| x.min(hit)));
            }
        }
        if let Some((start, end)) = best {
            exp.push(Match {
                id: spec.id,
                start,
                end,
            })
        }
    }
    let mut got = m.find_all(&text);
    got.sort_unstable_by_key(|h| h.id);
    assert_eq!(got, exp, "{text:?} {rules:?}");
    assert_eq!(
        m.find(&text),
        exp.iter().min_by_key(|h| (h.start, h.end, h.id)).copied(),
        "{text:?} {rules:?}"
    );
    let mut ids = m.match_ids(&text);
    ids.sort_unstable();
    assert_eq!(
        ids,
        exp.iter().map(|h| h.id).collect::<Vec<_>>(),
        "{text:?} {rules:?}"
    );
    assert_eq!(m.is_match(&text), !ids.is_empty(), "{text:?}");
    let witness = m.find_any(&text);
    assert_eq!(witness.is_some(), !ids.is_empty());
    assert!(witness.is_none_or(|id| ids.contains(&id)));
}
#[test]
fn model_joined() {
    let mut state = 2718281828u64;
    let mut rng = |n: usize| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as usize % n
    };
    for dict in 0..64 {
        let mut b = Matcher::builder();
        let mut rules = vec![];
        for r in 0..(3 + rng(64)) {
            let mut term = || rng(TERMS.len());
            let p = term();
            let mut q = Some(term());
            let mut veto = Some(term());
            let mut alt = Some(term());
            if q == Some(p) || rng(3) > 0 {
                q = None;
            }
            if alt == Some(p) || rng(3) > 0 {
                alt = None;
            }
            if veto == Some(p) || veto == q || veto == alt || rng(3) > 0 {
                veto = None;
            }
            let compact = if r < 2 { r == 0 } else { rng(2) == 1 };
            let spec = Spec {
                compact,
                id: 17 + r as u32 * 79,
                p,
                q,
                veto,
                alt,
            };
            let mut expr = TERMS[p].to_owned();
            if let Some(a) = alt {
                expr.push('|');
                expr.push_str(TERMS[a]);
            }
            if let Some(q) = q {
                expr.push('&');
                expr.push_str(TERMS[q]);
            }
            if let Some(v) = veto {
                expr.push('~');
                expr.push_str(TERMS[v]);
            }
            let flag = if compact {
                T::NORMALIZE | T::DELETE
            } else {
                T::NORMALIZE
            };
            b = b.add_expression(spec.id, flag, expr);
            rules.push(spec)
        }
        let m = b.build().unwrap();
        for n in 0..512 {
            let items = 1 + rng(40);
            let doc = (0..items).map(|_| rng(INPUT.len())).collect::<Vec<_>>();
            let prefix = match n % 32 {
                0 => 4096,
                1 => 65536,
                2 => 4095,
                3 => 384,
                4..=9 => 120 + rng(12),
                10..=13 => 58 + rng(9),
                _ => 0,
            };
            check(&doc, prefix, &m, &rules);
        }
        println!("dictionary {dict}");
    }
}
#[test]
fn model_tiles() {
    let mut state = 314159265u64;
    let mut rng = |n: usize| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as usize % n
    };
    let mut b = Matcher::builder();
    let mut rules = vec![];
    for (id, &word) in TERMS.iter().enumerate() {
        for compact in [false, true] {
            let n = 120 + id as u32 * 31 + compact as u32;
            let flag = if compact {
                T::NORMALIZE | T::DELETE
            } else {
                T::NORMALIZE
            };
            b = b.add_literal(n, flag, word);
            rules.push(Spec {
                compact,
                id: n,
                p: id,
                q: None,
                veto: None,
                alt: None,
            })
        }
    }
    let m = b.build().unwrap();
    for n in 0..256 {
        let items = 20 + rng(80);
        let mut doc = (0..items).map(|_| rng(INPUT.len())).collect::<Vec<_>>();
        if n % 16 == 0 {
            doc.splice(5..5, std::iter::repeat_n(18, 65537));
        }
        let prefix = 32768 - rng(36);
        check(&doc, prefix, &m, &rules);
    }
}
