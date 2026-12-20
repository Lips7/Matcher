use matcher_rs::{ProcessType as Pt, SimpleMatcher, SimpleMatcherBuilder};

pub const SIZES: [usize; 5] = [8, 32, 128, 512, 2048];

pub struct Fixtures {
    raw: SimpleMatcher,
    normalized: SimpleMatcher,
    matcher: SimpleMatcher,
    transformed: SimpleMatcher,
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
        let raw = SimpleMatcherBuilder::new()
            .add_word(Pt::None, 1, "needle")
            .build()
            .unwrap();
        let normalized = SimpleMatcherBuilder::new()
            .add_word(Pt::Normalize, 1, "needle")
            .build()
            .unwrap();
        let matcher = SimpleMatcherBuilder::new()
            .add_word(Pt::None, 1, "needle")
            .add_word(Pt::None, 2, "other&word~veto")
            .build()
            .unwrap();
        let transformed = SimpleMatcherBuilder::new()
            .add_word(
                Pt::VariantNorm | Pt::Delete | Pt::Normalize,
                1,
                "needle&word~veto",
            )
            .add_word(Pt::Romanize, 2, "missing")
            .build()
            .unwrap();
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

    pub fn cases(&self) -> [(&'static str, &SimpleMatcher, &str); 14] {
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
