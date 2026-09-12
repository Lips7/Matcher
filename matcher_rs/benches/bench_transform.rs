#[path = "common/mod.rs"]
mod common;

use std::{collections::HashMap, hint::black_box};

use common::{CN_HAYSTACK, DEFAULT_RULE_COUNT, EN_HAYSTACK, build_literal_map, wrap_table};
use divan::{Bencher, counter::BytesCount};
use matcher_rs::{ProcessType, SimpleMatcher};

// ── Text Transform
// ───────────────────────────────────────────────────────────── Question: How
// does each text transformation step affect end-to-end matcher throughput?

mod text_transform {
    use super::*;

    const CN_TRANSFORMS: &[ProcessType] = &[
        ProcessType::VariantNorm,
        ProcessType::Delete,
        ProcessType::Normalize,
        ProcessType::Romanize,
        ProcessType::RomanizeChar,
        ProcessType::EmojiNorm,
    ];

    const EN_TRANSFORMS: &[ProcessType] = &[
        ProcessType::Delete,
        ProcessType::Normalize,
        ProcessType::EmojiNorm,
    ];

    #[divan::bench(args = CN_TRANSFORMS, max_time = 5)]
    fn cn(bencher: Bencher, pt: ProcessType) {
        let table = wrap_table(pt, build_literal_map("cn", DEFAULT_RULE_COUNT, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = CN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }

    #[divan::bench(args = EN_TRANSFORMS, max_time = 5)]
    fn en(bencher: Bencher, pt: ProcessType) {
        let table = wrap_table(pt, build_literal_map("en", DEFAULT_RULE_COUNT, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }
}

// ── Fused Romanize ─────────────────────────────────────────────────────────
// Question: What is the end-to-end cost of the fused charwise Romanize path
// across input sizes, dense-hit/miss scenarios, and public search APIs?
// `is_match` dense-hit cases intentionally exit on the first repeated unit;
// `process` scans the full input and reports every matching rule once.

mod fused_romanize {
    use super::*;

    const CASES: &[&str] = &[
        "short_hit",
        "short_miss",
        "medium_hit",
        "medium_miss",
        "long_hit",
        "long_miss",
    ];

    fn build_case(case: &str) -> (SimpleMatcher, String) {
        let (target_len, unit) = match case {
            "short_hit" => (32, "中国"),
            "short_miss" => (32, "日本"),
            "medium_hit" => (4 * 1024, "中国"),
            "medium_miss" => (4 * 1024, "日本"),
            "long_hit" => (200 * 1024, "中国"),
            "long_miss" => (200 * 1024, "日本"),
            _ => unreachable!("unknown fused Romanize case: {case}"),
        };

        let mut words = build_literal_map("cn", DEFAULT_RULE_COUNT, false);
        words.insert(1, "中国".to_owned());
        let matcher = SimpleMatcher::new(&wrap_table(ProcessType::Romanize, words)).unwrap();

        let mut text = String::with_capacity(target_len + unit.len());
        while text.len() < target_len {
            text.push_str(unit);
        }
        let expected_hit = case.ends_with("_hit");
        assert_eq!(
            matcher.is_match(&text),
            expected_hit,
            "fused Romanize fixture {case} does not match its label"
        );
        (matcher, text)
    }

    #[divan::bench(args = CASES, max_time = 5)]
    fn process(bencher: Bencher, case: &str) {
        let (matcher, text) = build_case(case);
        bencher.counter(BytesCount::new(text.len())).bench(|| {
            black_box(matcher.process(black_box(&text)));
        });
    }

    #[divan::bench(args = CASES, max_time = 5)]
    fn is_match(bencher: Bencher, case: &str) {
        let (matcher, text) = build_case(case);
        bencher.counter(BytesCount::new(text.len())).bench(|| {
            black_box(matcher.is_match(black_box(&text)));
        });
    }
}

// ── Combined Process Types
// ───────────────────────────────────────────────────── Question: How do
// multi-transform pipelines compare to single transforms?

mod combined_process_types {
    use super::*;

    const COMBOS: &[ProcessType] = &[
        ProcessType::DeleteNormalize,
        ProcessType::VariantNormDeleteNormalize,
    ];

    #[divan::bench(args = COMBOS, max_time = 5)]
    fn process_cn(bencher: Bencher, pt: ProcessType) {
        let table = wrap_table(pt, build_literal_map("cn", DEFAULT_RULE_COUNT, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = CN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }

    #[divan::bench(max_time = 5)]
    fn multi_pt_table(bencher: Bencher) {
        let slice = DEFAULT_RULE_COUNT / 3;
        let table = HashMap::from([
            (
                ProcessType::DeleteNormalize,
                build_literal_map("cn", slice, true),
            ),
            (
                ProcessType::VariantNormDeleteNormalize,
                build_literal_map("cn", slice, true),
            ),
            (
                ProcessType::None,
                build_literal_map("en", DEFAULT_RULE_COUNT - slice * 2, true),
            ),
        ]);
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = CN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }
}

fn main() {
    divan::main()
}
