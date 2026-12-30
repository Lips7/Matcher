// Compare a joint raw + normalization expression dictionary with the union
// of two independently compiled scopes that cannot use the joined scanner.
use matcher_rs::{Match, Matcher, Transform};
const SEED: u64 = 0xed29_6661_3486_1877;
const FAMILIES: [(&str, &str); 8] = [
    ("α", "Α"),
    ("ж", "Ж"),
    ("σ", "Σ"),
    ("ё", "Ё"),
    ("θ", "Θ"),
    ("δ", "Δ"),
    ("å", "Å"),
    ("й", "Й"),
];
const NEIGHBORS: &[&str] = &[
    "", " ", "_", "1", ".", "℃", "Ŀ", "ß", "㍿", "㍿㍿", "㈱", "株", "Å", "ﬃ", "ᾈ", "猫", "🐱",
    "𐐀", "𝛂", "𝐀", "™", "ς", "ϑ", "…", "\u{301}", "\u{200D}",
];
struct Rng(u64);
impl Rng {
    fn n(&mut self, k: usize) -> usize {
        let mut a = self.0;
        a ^= a << 13;
        a ^= a >> 7;
        a ^= a << 17;
        self.0 = a;
        (a as usize) % k
    }
    fn pick<'a>(&mut self, x: &[&'a str]) -> &'a str {
        x[self.n(x.len())]
    }
}

fn examine(f: usize, n: usize, mode: usize) -> (usize, usize, usize, usize, usize) {
    let (k, u) = FAMILIES[f];
    let mut g = Rng(SEED ^ (f as u64) << 32 ^ (n as u64) << 16 ^ mode as u64);
    let mut rules = Vec::new();
    let mut put = |scope: usize, s: String| {
        let id = ((rules.len() * 9973 + f * 71 + n * 19 + mode) % 65521) as u32;
        rules.push((id, scope, s));
        id
    };
    // All literal initials stay outside ASCII after normalization.
    // Uppercase raw terms require remapping. Both scopes require guards.
    let veto = if mode % 2 == 1 { "~я" } else { "" };
    let alpha = put(1, format!(r"\bα\b{veto}"));
    put(0, format!(r"\b{u}\b{veto}"));
    put(0, format!(r"\b{k}\b{veto}"));
    put(1, format!(r"\b{k}\b{veto}"));
    put(0, format!("{k}|{u}{{2,4}}~Я"));
    put(1, format!("{k}{k}{{2,3}}~я"));
    put(0, format!("{u}{u}{{2,}}~卍"));
    put(1, format!("{k}|株{{2,}}~罰"));
    put(1, format!("株式会社{{2}}{veto}"));
    put(0, format!("㍿|会社{veto}"));
    put(1, format!("式会&社~甲"));
    put(1, format!("αα{{2,}}~罰"));
    put(0, format!("{u}&社~㍿"));
    put(1, format!("{k}&社~甲"));
    // Vary the number of distinct raw spellings of a single terminal.
    let triples: Vec<String> = (0..8)
        .map(|i| {
            (0..3)
                .map(|j| if i & (1 << j) == 0 { k } else { u })
                .collect()
        })
        .collect();
    for (i, w) in triples[..n].iter().enumerate() {
        put(
            0,
            match mode / 2 {
                0 => format!(r"\b{w}\b{veto}"),
                1 => format!("{w}{{{},{}}}{veto}", i % 3 + 1, i % 3 + 2),
                2 => format!(r"\b{w}|{u}{k}\b{{2,}}{veto}"),
                _ => format!("{w}&α~罰"),
            },
        );
    }
    put(1, format!("{}{{2,4}}{veto}", triples[0]));
    match mode / 2 {
        0 => {}
        1 => {
            put(1, format!("{k}ffi|{k}ss{veto}"));
            put(0, format!("{u}ﬃ|{k}ß{veto}"));
            put(1, format!("ἀι|ι{k}{veto}"));
        }
        2 => {
            put(1, format!("{}~罰", k.repeat(32)));
            put(0, format!("{}~罰", u.repeat(32)));
            put(1, format!("{k}株式会社{k}{veto}"));
        }
        _ => {
            for i in 0..96 {
                put(i % 2, format!(r"\b詞{i}終\b{veto}"));
            }
        }
    }
    let build = |mask: usize| {
        let mut b = Matcher::builder();
        for (id, scope, s) in rules.iter().rev() {
            if mask & (1 << scope) != 0 {
                b = b.add_expression(
                    *id,
                    if *scope == 0 {
                        Transform::NONE
                    } else {
                        Transform::NORMALIZE
                    },
                    s,
                );
            }
        }
        let m = b.build().unwrap();
        for (id, scope, s) in &rules {
            assert_eq!(
                m.rule(*id).is_some(),
                mask & (1 << scope) != 0,
                "skipped {f}/{n}/{mode} {s}"
            );
        }
        m
    };
    let (raw, norm, both) = (build(1), build(2), build(3));
    // Hand-checked alpha guard and source-byte ranges, independent of the reference union.
    for (text, range) in [
        ("𝛂", Some(0..4)),
        ("👋𝛂", Some(4..8)),
        ("℃Α", None),
        ("Α℃", Some(0..2)),
        ("ĿΑ", Some(2..4)),
        ("ΑĿ", None),
        ("Α ㍿ я", (mode % 2 == 0).then_some(0..2)),
    ] {
        assert_eq!(
            both.find_all(text)
                .iter()
                .find(|h| h.id == alpha)
                .map(Match::range),
            range,
            "guard or replay {f}/{n}/{mode} {text:?}"
        );
    }
    let mut inputs: Vec<String> = [
        "",
        " ",
        "👋",
        "𐐀",
        "𝛂",
        "α",
        "Α",
        "㍿㍿",
        "株式会社㍿",
        "㍿株式会社",
        "㈱㈱㍿",
        "𝛂 α Α",
        "𝛂𝛂αα",
        "ΑΑΑ𝛂α",
        "α 𝛂 ㍿ Я",
        "℃Α",
        "Α℃",
        "ĿΑ",
        "ΑĿ",
        "詞0終 詞33終 詞95終",
        "αααααα ㍿ 罰",
        "α ㍿ я",
    ]
    .map(String::from)
    .into();
    for x in NEIGHBORS {
        for w in [k, u] {
            inputs.push(format!("{x}{w}"));
            inputs.push(format!("{w}{x}"));
            inputs.push(format!("{w}{w}{x}{w}{w}{x}{w}{w}"));
        }
    }
    for w in &triples {
        inputs.push(w.clone());
        inputs.push(format!("{w}{w}"));
        inputs.push(format!("{w} {w} {k} {u} 𝛂 ㍿ 罰 Я"));
    }
    for w in [k, u] {
        inputs.push(w.repeat(33));
        inputs.push(format!("{w}ﬃ {w}ß {w}ffi {w}ss ᾈ{w}"));
        inputs.push(format!("{w}㍿{w}"));
        for x in ["㍿", "𝛂", "🐱", "𐐀", "Å", "ᾈ"] {
            inputs.push(format!("{w} {w} {x}"));
            inputs.push(format!("{w} {x} {w}"));
            inputs.push(format!("{w} {w} {x} я 罰"));
        }
    }
    for len in [
        31usize, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257, 383, 384, 385, 511, 512, 513,
        4096,
    ] {
        for x in ["㍿", "𝛂", "Ŀ", "🍒"] {
            let mut t = format!("{u}{k}{u} ");
            let end = format!("{x} {k} {u} Я 罰");
            t.push_str(&" ".repeat(len - t.len() - end.len()));
            t.push_str(&end);
            assert_eq!(t.len(), len);
            inputs.push(t);
        }
    }
    for _ in 0..128 {
        let mut s = String::new();
        for _ in 0..(2 + g.n(27)) {
            s.push_str(match g.n(11) {
                0..=2 => g.pick(NEIGHBORS),
                3 => &triples[g.n(n)],
                4 => g.pick(&[
                    "𝛂", "α", "㍿", "㈱", "罰", "Я", "я", "社", "株", "式会", "ᾈ", "会社",
                ]),
                5 => g.pick(&[" ", ".", "-", "Я", "я", "罰"]),
                6 | 7 => k,
                _ => u,
            });
        }
        inputs.push(s);
    }
    // Shuffle hits, misses and replay cases to exercise scratch reuse.
    for i in (1..inputs.len()).rev() {
        let j = g.n(i + 1);
        inputs.swap(i, j);
    }
    let docs: Vec<_> = inputs.iter().map(String::as_str).collect();
    let (yes, any, first, mut ids, mut all) = (
        both.batch_is_match(&docs),
        both.batch_find_any(&docs),
        both.batch_find(&docs),
        both.batch_match_ids(&docs),
        both.batch_find_all(&docs),
    );
    let poison = Match {
        id: u32::MAX,
        start: 999,
        end: 1000,
    };
    let mut reused_ids = vec![vec![u32::MAX]; docs.len() + 3];
    let mut reused_hits = vec![vec![poison]; docs.len() + 1];
    both.batch_match_ids_into(&docs, &mut reused_ids);
    both.batch_find_all_into(&docs, &mut reused_hits);
    assert_eq!(
        [
            yes.len(),
            any.len(),
            first.len(),
            ids.len(),
            all.len(),
            reused_ids.len(),
            reused_hits.len()
        ],
        [docs.len(); 7]
    );
    let mut hits = 0;
    let mut reuse_i = vec![u32::MAX];
    let mut reuse_h = vec![poison];
    for (j, &s) in docs.iter().enumerate() {
        let mut expected = raw.find_all(s);
        expected.extend(norm.find_all(s));
        expected.sort_by_key(|h| h.id);
        let target: Vec<_> = expected.iter().map(|h| h.id).collect();
        let win = expected
            .iter()
            .min_by_key(|h| (h.start, h.end, h.id))
            .copied();
        let mut a = both.find_all(s);
        let mut b = both.match_ids(s);
        both.match_ids_into(s, &mut reuse_i);
        both.find_all_into(s, &mut reuse_h);
        let label = (f, n, mode, j, s.len());
        for (index, row) in [&mut a, &mut all[j], &mut reuse_h, &mut reused_hits[j]]
            .into_iter()
            .enumerate()
        {
            row.sort_by_key(|h| h.id);
            assert_eq!(*row, expected, "matches {index} {label:?} {s:?}");
        }
        for (index, row) in [&mut b, &mut ids[j], &mut reuse_i, &mut reused_ids[j]]
            .into_iter()
            .enumerate()
        {
            row.sort_unstable();
            assert_eq!(*row, target, "IDs {index} {label:?} {s:?}");
        }
        for y in [both.is_match(s), yes[j]] {
            assert_eq!(y, !expected.is_empty(), "boolean {label:?} {s:?}");
        }
        for r in [both.find_any(s), any[j]] {
            assert!(
                r.map_or(target.is_empty(), |id| target.contains(&id)),
                "witness {label:?} {s:?}"
            );
        }
        for r in [both.find(s), first[j]] {
            assert_eq!(r, win, "first {label:?} {s:?}");
        }
        hits += expected.len();
    }
    both.batch_match_ids_into(&[], &mut reused_ids);
    both.batch_find_all_into(&[], &mut reused_hits);
    assert!(reused_ids.is_empty() && reused_hits.is_empty());
    (
        docs.len(),
        rules.len(),
        hits,
        docs.iter().filter(|s| s.len() <= 128).count(),
        docs.iter().filter(|s| s.len() < 384).count(),
    )
}
fn main() {
    println!("seed {SEED:#x} families {} modes 8", FAMILIES.len());
    let (mut docs, mut sets, mut rules, mut hits, mut small, mut medium) = (0, 0, 0, 0, 0, 0);
    for n in 1..=7 {
        for f in 0..FAMILIES.len() {
            for mode in 0..8 {
                let (d, r, h, a, b) = examine(f, n, mode);
                docs += d;
                rules += r;
                hits += h;
                small += a;
                medium += b;
                sets += 1;
            }
        }
        println!(
            "raw triples {n} cumulative sets {sets} documents {docs} rules {rules} expected proofs {hits}"
        );
    }
    println!("examples at most 128 bytes {small}, below 384 bytes {medium}");
    println!(
        "PASS {sets} dictionaries {docs} document-fixture pairs {} core checks {} buffer checks {} explicit source and guard checks",
        docs * 10,
        docs * 4,
        sets * 7
    );
}
