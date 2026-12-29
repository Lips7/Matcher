// Differential check of the public matcher, using two independent scope matchers.
// Each family's first spelling is canonical. Vary the number of raw pattern
// rows under one normalized terminal through the 7->8 transition.
use matcher_rs::{Matcher, Transform};

const SEED: u64 = 0x645b_792d_d23b_f91a;
const KEYS: [([&str; 10], &str); 7] = [
    (
        [
            "abc",
            "ABC",
            "Abc",
            "aBc",
            "abC",
            "ＡＢＣ",
            "ａbc",
            "aＢc",
            "ABc",
            "ＡbC",
        ],
        "b",
    ),
    (
        [
            "ss", "ß", "ẞ", "SS", "Ss", "sS", "ＳＳ", "ｓＳ", "sＳ", "Ｓs",
        ],
        "s",
    ),
    (
        [
            "ffi",
            "ﬃ",
            "ﬀi",
            "fﬁ",
            "ＦＦＩ",
            "FFI",
            "Ffi",
            "ffI",
            "FFi",
            "Fﬁ",
        ],
        "fi",
    ),
    (
        [
            "a株式会社a",
            "A㍿a",
            "Ａ㍿A",
            "a㍿a",
            "a㍿A",
            "Ａ㍿a",
            "A株式会社A",
            "a株式会社Ａ",
            "ａ㍿ａ",
            "A㍿Ａ",
        ],
        "式会",
    ),
    (
        ["σσ", "ΣΣ", "ςσ", "ςΣ", "σΣ", "Σς", "ςς", "σς", "Σσ", "Ϲσ"],
        "σ",
    ),
    (
        [
            "ёлка", "Ёлка", "ёЛка", "ёлКа", "ёлкА", "ЁЛка", "ЁлКа", "ЁлкА", "ёЛКа", "ЁЛКА",
        ],
        "лк",
    ),
    (
        [
            "kg", "㎏", "KG", "Kg", "kG", "Kg", "ＫＧ", "Ｋg", "kＧ", "KG",
        ],
        "k",
    ),
];
const SIDES: [&str; 16] = [
    "", " ", "_", ".", "—", "猫", "ß", "㍿", "™", "👋", "，", "é", "\u{301}", "\u{200d}", "1", "σ",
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
fn examine(f: usize, n: usize, mode: usize) -> (usize, usize, usize) {
    let (words, part) = KEYS[f];
    let k = words[0];
    let mut g = Rng(SEED ^ (f as u64) << 32 ^ (n as u64) << 16 ^ mode as u64);
    let mut rules = Vec::new();
    let mut put = |scope: usize, s: String| {
        let id = ((rules.len() * 9973 + f * 71 + n * 19 + mode) % 65521) as u32;
        rules.push((id, scope, s));
    };
    // Mode zero keeps exactly n distinct source rows under the target key.
    // The other keys qualify the group even for n=1.
    for (i, &w) in words[..n].iter().enumerate() {
        let z = words[(i + 1) % n];
        put(
            0,
            match mode {
                0 => format!(r"\b{w}\b"),
                1 => format!("{w}{{{},{}}}", i % 3 + 1, i % 3 + 2),
                2 => format!(r"\b{w}\b~STOP"),
                3 => format!(r"\b{w}|{z}\b{{2,3}}"),
                4 => format!("{w}|{part}{{2,}}~warn"),
                5 => format!("{w}&go~stop"),
                6 => format!("{w}|delta~STOP"),
                _ => format!(r"{w}|\b{part}\b{{2,}}&go"),
            },
        );
    }
    let veto = if mode == 2 { "~STOP" } else { "" };
    put(0, format!(r"\bZeta\b{veto}"));
    put(1, format!(r"\b{k}\b{veto}"));
    put(1, format!("Bravo|Delta{veto}"));
    put(1, format!("echo~warn"));
    if mode > 0 {
        put(1, format!("{k}|{part}{{2,4}}{veto}"));
        put(1, format!(r"\b{part}\b{{2,}}{veto}"));
        put(0, format!(r"\b{part}\b~ＷＡＲＮ"));
        put(0, format!("ß|ẞ|ss{{2,}}{veto}"));
        put(0, format!("㍿|株式会社{{2,3}}{veto}"));
        put(1, format!(r"株|株式|株式会社{{2,}}{veto}"));
        put(1, format!("f|fi|ffi{{2,3}}{veto}"));
    }
    if mode == 5 {
        put(0, format!("{}~warn", "A".repeat(63 + ((f + n) % 3))));
    }
    if mode == 6 {
        for i in 0..172 {
            put(i % 2, format!(r"\b詞{i}終\b"));
        }
    }
    if mode == 7 {
        for i in 0..n {
            put(i % 2, format!("common|{k}{{{},}}", i + 2));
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
    let mut inputs = vec![
        String::new(),
        "👋".into(),
        " ".into(),
        "ßẞssSS".into(),
        "㍿株式会社㈱".into(),
        "ﬃffiﬀi".into(),
        "Zeta zeta".into(),
        "™Δ".into(),
        "A".repeat(67),
        "common".repeat(12),
        "詞1終 詞122終".into(),
    ];
    for w in words {
        inputs.push(w.to_owned());
        inputs.push(format!("!{w}!{w}! {part} go"));
        inputs.push(format!(" {w} {k} {w} go STOP"));
        inputs.push(format!("猫{w}́{part} {w} {w} ＳＴＯＰ"));
    }
    for size in [
        31usize, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257, 511, 512, 513, 1024, 4095, 4096,
        4097, 8192,
    ] {
        let w = words[g.n(n)];
        let x = format!("{}{}{}", g.pick(&SIDES), w, g.pick(&SIDES));
        let mut t = format!("{x} {w} go ");
        if t.len() + w.len() + 5 <= size {
            t.push_str(&" ".repeat(size - t.len() - w.len() - 5));
            t.push_str(w);
            t.push_str(if size % 2 == 0 { " STOP" } else { " warn" });
            assert_eq!(t.len(), size);
        }
        inputs.push(t);
        inputs.push(format!(
            "{}{w} {k} {part} {w} {}",
            " ".repeat(size - 1),
            g.pick(&SIDES)
        ));
    }
    if n == 7 || n == 8 {
        for len in [65535usize, 65536, 65537] {
            let mut t = format!("㍿ ﬃ {} go ", words[n - 1]);
            t.push_str(&" ".repeat(len - t.len() - k.len() - 5));
            t.push_str(k);
            t.push_str(" STOP");
            assert_eq!(t.len(), len);
            inputs.push(t);
        }
    }
    for _ in 0..32 {
        let mut s = String::new();
        for _ in 0..(3 + g.n(30)) {
            s.push_str(match g.n(8) {
                0 | 1 | 2 => g.pick(&SIDES),
                3 => g.pick(&[
                    "STOP",
                    "stop",
                    "ＷＡＲＮ",
                    "ＳＴＯＰ",
                    "go",
                    "GO",
                    "Zeta",
                    "Delta",
                    "warn",
                    "Bravo",
                    "echo",
                ]),
                4 => part,
                5 => g.pick(&words),
                _ => g.pick(&words[..n]),
            });
        }
        inputs.push(s);
    }
    // Exercise scratch reuse, empty rows and order-independent batch answers.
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
    assert_eq!(
        [yes.len(), any.len(), first.len(), ids.len(), all.len()],
        [docs.len(); 5]
    );
    let mut hits = 0;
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
        a.sort_by_key(|h| h.id);
        let mut b = both.match_ids(s);
        b.sort_unstable();
        ids[j].sort_unstable();
        all[j].sort_by_key(|h| h.id);
        let label = (f, n, mode, j, s.len());
        assert_eq!(a, expected, "single all {label:?}");
        assert_eq!(all[j], expected, "batch all {label:?}");
        assert_eq!(b, target, "single ids {label:?}");
        assert_eq!(ids[j], target, "batch ids {label:?}");
        for y in [both.is_match(s), yes[j]] {
            assert_eq!(y, !expected.is_empty(), "boolean {label:?}");
        }
        for r in [both.find_any(s), any[j]] {
            assert!(
                r.map_or(target.is_empty(), |id| target.contains(&id)),
                "witness {label:?}"
            );
        }
        for r in [both.find(s), first[j]] {
            assert_eq!(r, win, "first {label:?}");
        }
        hits += expected.len();
    }
    (docs.len(), rules.len(), hits)
}
fn main() {
    println!("seed {SEED:#x} family count {} modes 8", KEYS.len());
    let (mut docs, mut sets, mut rules, mut hits) = (0, 0, 0, 0);
    for n in 1..=10 {
        for f in 0..KEYS.len() {
            for mode in 0..8 {
                let (d, r, h) = examine(f, n, mode);
                docs += d;
                rules += r;
                hits += h;
                sets += 1;
            }
        }
        println!(
            "variants {n} cumulative sets {sets} documents {docs} rules {rules} expected proofs {hits}"
        );
    }
    println!(
        "PASS {sets} dictionaries {docs} document-fixture pairs {} interface checks",
        docs * 10
    );
}
