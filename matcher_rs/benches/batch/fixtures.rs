use super::dictionary::Dictionary;
use matcher_rs::{Matcher, RuleKind, Transform};

pub const SIZES: [usize; 5] = [8, 32, 128, 512, 2048];

pub struct Fixtures {
    ascii: (Matcher, u64),
    split: (Matcher, u64),
    boundary: [String; 3],
    balanced: String,
    early: String,
    prefix: String,
    outlier: String,
    raw: (Matcher, u64),
    normalized: (Matcher, u64),
    matcher: (Matcher, u64),
    transformed: (Matcher, u64),
    long_miss: String,
    long_hit: String,
    long_late: String,
    transformed_text: String,
}

impl Default for Fixtures {
    fn default() -> Self {
        Self::new()
    }
}

impl Fixtures {
    pub fn new() -> Self {
        let build = |rules: &[_]| {
            let dict = Dictionary {
                kind: RuleKind::Expression,
                rules,
            };
            let m = dict.build();
            let digest = dict.verify(&m);
            (m, digest)
        };
        let raw = build(&[(Transform::NONE, 1, "needle".into())]);
        let normalized = build(&[(Transform::NORMALIZE, 1, "needle".into())]);
        let matcher = build(&[
            (Transform::NONE, 1, "needle".into()),
            (Transform::NONE, 2, "other&word~veto".into()),
        ]);
        let transformed = build(&[
            (
                Transform::VARIANT | Transform::DELETE | Transform::NORMALIZE,
                1,
                "needle&word~veto".into(),
            ),
            (Transform::ROMANIZE, 2, "missing".into()),
        ]);
        // Vary both ends to avoid a shared-byte prefilter or suffix.
        let mut words: Vec<_> = (0..1024)
            .map(|i| {
                (
                    Transform::NONE,
                    i,
                    format!(
                        "{}{:04}",
                        (b'a' + (i % 26) as u8) as char,
                        (i * 1009) % 10000
                    ),
                )
            })
            .collect();
        let ascii = build(&words);
        words.extend((0..1024).map(|i| {
            (
                Transform::NONE,
                1024 + i,
                format!(
                    "{}{}",
                    char::from_u32(0x5000 + i).unwrap(),
                    if i % 2 == 0 { "猫" } else { "犬" }
                ),
            )
        }));
        words.push((Transform::NONE, 2048, "overlappinglongword".into()));
        Self {
            ascii,
            split: build(&words),
            early: format!("a0000{}", ".".repeat(8187)),
            prefix: format!("...a0000{}", ".".repeat(1016)),
            balanced: format!("{}a0000", ".".repeat(1019)),
            outlier: format!("{}a0000", ".".repeat(8192 - 7 * 8 - 5)),
            boundary: [4095, 4096, 4097].map(|n| format!("{}a0000", ".".repeat(n - 5))),
            raw,
            normalized,
            matcher,
            transformed,
            long_miss: "z".repeat(8192),
            long_hit: format!("needle {}", "z".repeat(8192)),
            long_late: format!("{} needle", "z".repeat(8192)),
            transformed_text: "中Ａ-文 abc 字 ".repeat(32),
        }
    }

    pub fn cases(&self) -> [(&'static str, &(Matcher, u64), &str); 25] {
        [
            ("ascii-varied", &self.ascii, ""),
            (
                "ascii-dense",
                &self.ascii,
                "a0000b1009c2018d3027e4036f5045a0000b1009",
            ),
            ("ascii-long-early", &self.ascii, &self.early),
            ("split-early", &self.split, &self.prefix),
            ("ascii-balanced", &self.ascii, &self.balanced),
            ("ascii-outlier", &self.ascii, &self.outlier),
            ("ascii-grouped", &self.ascii, &self.outlier),
            ("ascii-long-miss", &self.ascii, &self.long_miss),
            ("ascii-boundary", &self.ascii, ""),
            ("split-varied", &self.split, ""),
            ("split-boundary", &self.split, ""),
            ("short-hit", &self.matcher, "needle"),
            ("short-miss", &self.matcher, "nothing here"),
            ("long-miss", &self.matcher, &self.long_miss),
            ("long-early-hit", &self.matcher, &self.long_hit),
            ("transform", &self.transformed, &self.transformed_text),
            ("raw-direct-short-hit", &self.raw, "needle"),
            ("raw-direct-short-miss", &self.raw, "nothing here"),
            ("raw-direct-long-early", &self.raw, &self.long_hit),
            ("raw-direct-long-late", &self.raw, &self.long_late),
            ("raw-direct-long-miss", &self.raw, &self.long_miss),
            ("raw-direct-mixed", &self.raw, ""),
            ("normalize-ascii-short", &self.normalized, "needle"),
            ("normalize-ascii-long", &self.normalized, &self.long_miss),
            ("normalize-mixed", &self.normalized, ""),
        ]
    }

    pub fn texts<'a>(&'a self, name: &str, text: &'a str, n: usize) -> Vec<&'a str> {
        // Same bytes and one late hit per row as the balanced case.
        if matches!(name, "ascii-outlier" | "ascii-grouped") {
            let mut docs = vec!["...a0000"; n];
            if name == "ascii-grouped" {
                docs[..n / 8].fill(text);
            } else {
                for row in docs.iter_mut().step_by(8) {
                    *row = text;
                }
            }
            return docs;
        }
        if name.ends_with("-varied") {
            return [
                "a0000 early",
                "",
                "miss",
                "倀猫",
                "a0000a0000",
                "late b1009",
                "倁犬",
                "other",
            ]
            .into_iter()
            .cycle()
            .take(n)
            .collect();
        }
        if name.ends_with("-boundary") {
            return self
                .boundary
                .iter()
                .map(String::as_str)
                .cycle()
                .take(n)
                .collect();
        }
        if name.ends_with("-mixed") {
            (0..n)
                .map(|i| match i % 5 {
                    0 => self.long_hit.as_str(),
                    1 => "needle",
                    2 => self.long_late.as_str(),
                    3 => "nothing here",
                    _ => self.long_miss.as_str(),
                })
                .collect()
        } else {
            vec![text; n]
        }
    }
}
