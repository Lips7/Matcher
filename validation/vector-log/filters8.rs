// Opt-in scan experiments. Dictionary and document streams are independent.
use super::{Dictionary, RuleKind, Runner, proof};
use matcher_rs::Transform as T;

struct Stream(u64);
impl Stream {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as usize % n
    }
    fn ascii(&mut self, n: usize) -> String {
        (0..n)
            .map(|_| (b'a' + self.pick(26) as u8) as char)
            .collect()
    }
}

pub(super) fn run(runner: &Runner, suite: &str) {
    let name = runner.case.as_deref().unwrap().split_once('/').unwrap().1;
    let mut parts = name.split('-');
    let family = parts.next().unwrap();
    let size = parts.next().unwrap().parse::<usize>().unwrap();
    let len = parts.next().unwrap().parse::<usize>().unwrap();
    let distribution = parts.next().unwrap();
    let rows = parts.next().unwrap_or("64").parse::<usize>().unwrap();
    assert_eq!(parts.next(), None);
    let mut seed = 0xcbf29ce484222325;
    proof::hash(&mut seed, suite.as_bytes());
    let mut words = Stream(seed);
    let mut text = Stream(!seed);
    let mut dictionary = Vec::new();
    let dir = std::path::PathBuf::from(std::env::var("MATCHER_BENCH_DATA").unwrap());
    let sources = match family {
        "english" | "bank" => {
            let file = match (family, suite) {
                ("bank", "filter") => "dev/bank.txt",
                ("bank", _) => "holdout/bank.txt",
                (_, "filter") => "dev/en-long.txt",
                (_, _) => "holdout/en-long.txt",
            };
            let pool = std::fs::read_to_string(dir.join(file))
                .unwrap()
                .to_ascii_lowercase();
            let words_src = std::fs::read_to_string(dir.join("en-1024.txt")).unwrap();
            if family == "bank" {
                let train = std::fs::read_to_string(dir.join("dev/bank.txt"))
                    .unwrap()
                    .to_ascii_lowercase();
                for term in train
                    .split(|c: char| !c.is_ascii_alphabetic())
                    .filter(|s| s.len() >= 4)
                {
                    if dictionary.len() == size {
                        break;
                    }
                    if !dictionary.iter().any(|s| s == term) {
                        dictionary.push(term.to_owned())
                    }
                }
            }
            let candidates: Vec<_> = words_src.lines().filter(|w| w.len() >= 4).collect();
            while dictionary.len() < size {
                let item = candidates[words.pick(candidates.len())].to_owned();
                if !dictionary.contains(&item) {
                    dictionary.push(item);
                }
            }
            Some(pool)
        }
        "random" | "mixed" => {
            while dictionary.len() < size {
                let width = 4 + words.pick(6);
                let mut item = words.ascii(width);
                if family == "mixed" && dictionary.len() % 3 == 2 {
                    item.insert(2, ['🚲', 'λ', 'ж', '猫'][words.pick(4)]);
                }
                if !dictionary.contains(&item) {
                    dictionary.push(item);
                }
            }
            None
        }
        _ => unreachable!(),
    };
    let rules: Vec<_> = dictionary
        .iter()
        .enumerate()
        .map(|(i, w)| (T::NONE, i as u32, w.clone()))
        .collect();
    let (matcher, _, digest) = runner.build_timed(Dictionary {
        kind: RuleKind::Literal,
        rules: &rules,
    });
    let docs: Vec<String> = (0..rows)
        .map(|row| {
            let n = if distribution == "skew" && row % 8 != 0 {
                24
            } else {
                len
            };
            let mut t = if let Some(pool) = &sources {
                if family == "bank" {
                    pool.lines()
                        .nth(row % pool.lines().count())
                        .unwrap()
                        .to_owned()
                } else {
                    let start = text.pick(pool.len() - n);
                    pool[start..start + n].to_owned()
                }
            } else {
                text.ascii(n)
            };
            let term = &dictionary[text.pick(size)];
            match distribution {
                "natural" => {}
                "late" => t.push_str(term),
                "early" => t.insert_str(0, term),
            "mostly" => if row%16 != 0 { t.insert_str(0, term) },
            "alternating" => if row%2 != 0 { t.insert_str(0, term) },
            "offset" => t.insert_str(80,term),
            "cluster" => if row >= rows/2 {t.insert_str(0,term)},
            "bursts" => if row >= rows/8 {t=term.repeat(n/term.len())},
            "prelude" => {t.truncate(96); while t.len()<n {t.push_str(term);}},
            "ragged" => if row%16 != 0 { t.truncate(12); t.insert_str(0,term); },
                "middle" => t.insert_str(t.len() / 2, term),
                "dense" | "near" | "repeat" | "false" => {
                    t.clear();
                    while t.len() < n {
                        let word = if distribution == "repeat" {
                            term
                        } else {
                            &dictionary[text.pick(size)]
                        };
                        t.push_str(word);
                        if distribution == "near" {
                            t.pop();
                            t.push('#');
                        }
                        if distribution == "false" {
                            t.insert(t.len() - 1, '#');
                        }
                    }
                }
                "skew" | "scatter" => match row % 5 {
                    0 => t.insert_str(0, term),
                    1 => t.push_str(term),
                    2 => t.insert_str(n / 2, term),
                    _ => {}
                },
                _ => unreachable!(),
            }
            t
        })
        .collect();
    let docs: Vec<_> = docs.iter().map(String::as_str).collect();
    let stats = proof::validate(&matcher, &docs);
    if std::env::var_os("SHOW_STATS").is_some() {
        eprintln!(
            "{}\t{}\t{}\t{}\t{}",
            name,
            docs.len(),
            stats.bytes,
            stats.matching_docs,
            stats.hits
        );
    }
    let proof = stats.comparison(digest);
    runner.serial(suite, name, &matcher, &docs, proof);
    runner.batch(suite, name, &matcher, &docs, proof);
}
