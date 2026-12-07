use std::{
    hash::{DefaultHasher, Hash, Hasher},
    hint::black_box,
    time::{Duration, Instant},
};

pub struct Case {
    pub name: &'static str,
    pub rules: Vec<(u8, u32, String)>,
    pub text: String,
    pub expected: usize,
    pub equivalent: bool,
}

pub fn cases() -> Vec<Case> {
    let mut cases = vec![
        case("tiny-miss", 1, "cat", "bus", 0),
        case("tiny-hit", 1, "cat", "a cat", 1),
        case(
            "ascii-long-early",
            1,
            "needle",
            &format!("needle{}", " filler".repeat(4_096)),
            1,
        ),
        case(
            "ascii-long-late",
            1,
            "needle",
            &format!("{} needle", " filler".repeat(4_096)),
            1,
        ),
        case(
            "ascii-proof-edge-hit-64",
            1,
            "needle",
            &format!("{}needle", " ".repeat(58)),
            1,
        ),
        case(
            "ascii-proof-edge-hit-65",
            1,
            "needle",
            &format!("{}needle", " ".repeat(59)),
            1,
        ),
        case("ascii-proof-edge-miss-64", 1, "needle", &"x".repeat(64), 0),
        case("ascii-proof-edge-miss-65", 1, "needle", &"x".repeat(65), 0),
        case("ascii-long-miss", 1, "needle", &" filler".repeat(4_096), 0),
        case(
            "normalize-long-ascii-miss",
            8,
            "needle",
            &" unchanged ASCII text".repeat(512),
            0,
        ),
        case("emoji-short", 64, "grinning_face", "😀", 1),
        case(
            "late-veto",
            1,
            "needle~veto",
            &format!("needle{} veto", " filler".repeat(4_096)),
            0,
        ),
        case(
            "boundary-repeats",
            1,
            r"\bcat\b&\bcat\b",
            &" a cat concatenate ".repeat(512),
            1,
        ),
        case(
            "cjk-sparse",
            1,
            "命中",
            &format!("{}命中", "无关内容".repeat(2_048)),
            1,
        ),
        case(
            "romanize-early",
            16,
            "zhong",
            &format!("中{}", "無關輸入".repeat(4_096)),
            1,
        ),
        case(
            "romanize-late",
            16,
            "zhong",
            &format!("{}中", "無關輸入".repeat(4_096)),
            1,
        ),
        case("romanize-miss", 16, "zhong", &"無關輸入".repeat(4_096), 0),
        case("delete-span", 4, "ab", &"a-b ".repeat(2_048), 1),
        case("delete-miss", 4, "ab", &"unrelated text ".repeat(128), 0),
        case(
            "mixed-expanded",
            16 | 64,
            "grinning_face",
            &"中😀 ".repeat(2_048),
            1,
        ),
        case(
            "mixed-expanded-late-hit",
            16 | 64,
            "grinning_face",
            &format!("{}😀", "😂".repeat(4_095)),
            1,
        ),
        case(
            "mixed-expanded-miss",
            16 | 64,
            "grinning_face",
            &"中文  ".repeat(2_048),
            0,
        ),
    ];
    for case in &mut cases {
        if case.name.starts_with("mixed-expanded") {
            case.equivalent = false;
        }
    }

    for (name, count, text) in [
        ("fanout-sparse-1000", 1_000, " token ".to_owned()),
        ("fanout-dense-10000", 10_000, " token ".repeat(256)),
    ] {
        cases.push(Case {
            name,
            rules: (0..count)
                .map(|id| (1, id as u32, "token".into()))
                .collect(),
            text,
            expected: count,
            equivalent: true,
        });
    }
    for (name, text, expected) in [
        ("fanout-specialized-hit-256", " token ".to_owned(), 256),
        ("fanout-specialized-empty-256", " unrelated ".to_owned(), 0),
    ] {
        cases.push(Case {
            name,
            rules: (0..256)
                .map(|id| {
                    (
                        1,
                        id,
                        if id % 2 == 0 { "token" } else { r"\btoken\b" }.into(),
                    )
                })
                .collect(),
            text,
            expected,
            equivalent: true,
        });
    }
    for (name, count, needle, prefix) in [
        ("ascii-dict-1000", 1_000, "word-000900!", "filler "),
        ("ascii-dict-100000", 100_000, "word-090000!", "filler "),
        ("cjk-dict-10000", 10_000, "词-009000!", "无关 "),
    ] {
        let start = if name.starts_with("ascii") {
            "word"
        } else {
            "词"
        };
        cases.push(Case {
            name,
            rules: (0..count)
                .map(|id| (1, id, format!("{start}-{id:06}!")))
                .collect(),
            text: format!("{}{needle}", prefix.repeat(512)),
            expected: 1,
            equivalent: true,
        });
    }
    for (name, size, start, filler) in [
        ("ascii-small-dict-miss", 8, "word", "ascii sample "),
        ("ascii-large-dict-miss", 10_000, "word", "ascii sample "),
        ("cjk-large-dict-miss", 10_000, "字", "中文无关内容 "),
    ] {
        cases.push(Case {
            name,
            rules: (0..size)
                .map(|id| (1, id, format!("{start}{id:06}!")))
                .collect(),
            text: filler.repeat(2_048),
            expected: 0,
            equivalent: true,
        });
    }

    for (name, hits) in [
        ("state-dict-miss", 0),
        ("state-dict-sparse", 1),
        ("state-dict-dense", 8_192),
    ] {
        use std::fmt::Write;

        let mut text = "中文 Text ".repeat(1_024);
        for id in (32_768 - hits)..32_768 {
            write!(&mut text, " word-{id:06}!").unwrap();
        }
        cases.push(Case {
            name,
            rules: (0..32_768)
                .map(|id| {
                    (
                        if id % 2 == 0 { 1 } else { 8 },
                        id,
                        format!("word-{id:06}!"),
                    )
                })
                .collect(),
            text,
            expected: hits as usize,
            equivalent: true,
        });
    }

    for (name, overlap, expected) in [
        ("views-overlap-low", false, 1),
        ("views-overlap-high", true, 3),
    ] {
        let mut rules = Vec::new();
        for (index, bits) in [1, 8, 64].into_iter().enumerate() {
            for id in 0..1_000 {
                let group = if overlap { 0 } else { index };
                rules.push((
                    bits,
                    index as u32 * 1_000 + id,
                    format!("group{group}-{id:06}!"),
                ));
            }
        }
        cases.push(Case {
            name,
            rules,
            text: format!("{} group0-000900!", "英文 ＦＵＬＬ 😀 plain ".repeat(512)),
            expected,
            equivalent: false,
        });
    }
    cases
}

fn case(name: &'static str, bits: u8, pattern: &str, text: &str, expected: usize) -> Case {
    Case {
        name,
        rules: vec![(bits, 0, pattern.into())],
        text: text.into(),
        expected,
        equivalent: true,
    }
}

pub fn verify(case: &Case, exists: bool, count: usize) {
    assert_eq!(count, case.expected, "{}", case.name);
    assert_eq!(exists, count != 0, "{}", case.name);
}

/// Fingerprint the public result multiset shared by the v1 and v2 APIs.
pub fn rule_set<'a>(case: &Case, matches: impl Iterator<Item = (u32, &'a str)>) {
    let mut sorted = matches.collect::<Vec<_>>();
    sorted.sort_unstable();
    let mut digest = DefaultHasher::new();
    sorted.hash(&mut digest);
    println!("{}\trule-set\t0\t{:016x}\t0\t1", case.name, digest.finish());
}

pub fn selected(case: &Case) -> bool {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    args.is_empty() || args.iter().any(|filter| case.name.contains(filter))
}

pub fn timing(name: &str, query: &str, mut run: impl FnMut() -> usize) {
    let mut iterations = 1;
    loop {
        let elapsed = run_sample(iterations, &mut run);
        if elapsed >= Duration::from_millis(12) {
            break;
        }
        iterations *= 2;
    }

    let mut per_call = [0.0; 5];
    for sample in &mut per_call {
        *sample = run_sample(iterations, &mut run).as_secs_f64() * 1e9 / iterations as f64;
    }
    per_call.sort_unstable_by(f64::total_cmp);
    println!(
        "{name}\t{query}\t{:.2}\t{:.2}\t{:.2}\t{iterations}",
        per_call[2], per_call[0], per_call[4]
    );
}

fn run_sample(iterations: usize, run: &mut impl FnMut() -> usize) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(run());
    }
    start.elapsed()
}
