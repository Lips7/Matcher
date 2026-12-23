use super::dictionary::Dictionary;
use matcher_rs::{Matcher, RuleKind, Transform};

pub const SIZES: [usize; 5] = [8, 32, 128, 512, 2048];

pub struct Fixtures {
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
        Self {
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

    pub fn cases(&self) -> [(&'static str, &(Matcher, u64), &str); 14] {
        [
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
