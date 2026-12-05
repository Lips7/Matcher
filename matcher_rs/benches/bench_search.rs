#[path = "common/mod.rs"]
mod common;

use std::hint::black_box;

use common::{
    CN_HAYSTACK, DEFAULT_RULE_COUNT, EN_HAYSTACK, RULE_COUNTS, build_literal_map,
    build_mixed_script_map, build_multi_process_table, build_shaped_map, wrap_table,
};
use divan::{Bencher, counter::BytesCount};
use matcher_rs::{ProcessType, SimpleMatcher};

mod any_match {
    use super::*;

    #[divan::bench(args = ["tiny_hit", "tiny_miss", "long_early_hit", "long_late_veto"], max_time = 5)]
    fn find_match(bencher: Bencher, scenario: &str) {
        let (rule, text, expected) = match scenario {
            "tiny_hit" => ("hit", "hit".to_owned(), Some(1)),
            "tiny_miss" => ("hit", "miss".to_owned(), None),
            "long_early_hit" => ("hit", format!("hit {}", " filler ".repeat(4_096)), Some(1)),
            "long_late_veto" => (
                "hit~veto",
                format!("hit {} veto", " filler ".repeat(4_096)),
                None,
            ),
            _ => unreachable!("unknown scenario"),
        };
        let matcher = matcher_rs::SimpleMatcherBuilder::new()
            .add_word(ProcessType::None, 1, rule)
            .build()
            .unwrap();
        assert_eq!(matcher.find_match(&text).map(|hit| hit.word_id), expected);
        bencher.bench_local(|| matcher.find_match(black_box(&text)));
    }
}

#[cfg(feature = "_fixed_plan")]
mod first_match {
    use super::*;

    #[divan::bench(args = ["raw_early", "raw_late_veto", "romanize", "delete"], max_time = 5)]
    fn original_position(bencher: Bencher, scenario: &str) {
        let (process_type, rule, text, expected) = match scenario {
            "raw_early" => (
                ProcessType::None,
                "a&b",
                "a xyz b ".repeat(2_048),
                Some((0, 7)),
            ),
            "raw_late_veto" => (
                ProcessType::None,
                "a&b~veto",
                format!("{} veto", "a xyz b ".repeat(2_048)),
                None,
            ),
            "romanize" => (
                ProcessType::Romanize,
                "zhong",
                "中国 ".repeat(2_048),
                Some((0, 3)),
            ),
            "delete" => (
                ProcessType::Delete,
                "ab",
                "a-b ".repeat(2_048),
                Some((0, 3)),
            ),
            _ => unreachable!("unknown scenario"),
        };
        let matcher = matcher_rs::SimpleMatcherBuilder::new()
            .add_word(process_type, 1, rule)
            .build()
            .unwrap();
        assert_eq!(
            matcher
                .find_first_match(&text)
                .map(|hit| (hit.start, hit.end)),
            expected
        );
        bencher.bench_local(|| matcher.find_first_match(black_box(&text)));
    }
}

// ── Search Mode
// ────────────────────────────────────────────────────────────────
// Question: How does simple-literal throughput compare to multi-transform?
//
// all_simple: PT=None, all literals  (is_match uses AC-direct fast path)
// general:    4 PTs via build_multi_process_table (full trie walk + state
// machine)

mod search_mode {
    use super::*;

    mod all_simple {
        use super::*;

        #[divan::bench(max_time = 5)]
        fn is_match(bencher: Bencher) {
            let table = wrap_table(
                ProcessType::None,
                build_literal_map("en", DEFAULT_RULE_COUNT, true),
            );
            let matcher = SimpleMatcher::new(&table).unwrap();
            let haystack = EN_HAYSTACK;
            bencher.counter(BytesCount::new(haystack.len())).bench(|| {
                for line in haystack.lines() {
                    let _ = black_box(matcher.is_match(line));
                }
            });
        }

        #[divan::bench(max_time = 5)]
        fn process(bencher: Bencher) {
            let table = wrap_table(
                ProcessType::None,
                build_literal_map("en", DEFAULT_RULE_COUNT, true),
            );
            let matcher = SimpleMatcher::new(&table).unwrap();
            let haystack = EN_HAYSTACK;
            bencher.counter(BytesCount::new(haystack.len())).bench(|| {
                for line in haystack.lines() {
                    let _ = black_box(matcher.process(line));
                }
            });
        }
    }

    mod general {
        use super::*;

        #[divan::bench(max_time = 5)]
        fn is_match(bencher: Bencher) {
            let table = build_multi_process_table(DEFAULT_RULE_COUNT);
            let matcher = SimpleMatcher::new(&table).unwrap();
            let haystack = EN_HAYSTACK;
            bencher.counter(BytesCount::new(haystack.len())).bench(|| {
                for line in haystack.lines() {
                    let _ = black_box(matcher.is_match(line));
                }
            });
        }

        #[divan::bench(max_time = 5)]
        fn process(bencher: Bencher) {
            let table = build_multi_process_table(DEFAULT_RULE_COUNT);
            let matcher = SimpleMatcher::new(&table).unwrap();
            let haystack = EN_HAYSTACK;
            bencher.counter(BytesCount::new(haystack.len())).bench(|| {
                for line in haystack.lines() {
                    let _ = black_box(matcher.process(line));
                }
            });
        }
    }
}

// ── Match vs No-Match
// ────────────────────────────────────────────────────────── Question: What's
// the throughput difference when patterns match vs. don't match?

mod match_vs_nomatch {
    use super::*;

    #[divan::bench(max_time = 5)]
    fn is_match_hit(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.is_match(line));
            }
        });
    }

    #[divan::bench(max_time = 5)]
    fn is_match_miss(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, false),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.is_match(line));
            }
        });
    }

    #[divan::bench(max_time = 5)]
    fn process_hit(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }

    #[divan::bench(max_time = 5)]
    fn process_miss(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, false),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }
}

// ── Scaling
// ────────────────────────────────────────────────────────────────────
// Question: How does throughput scale with rule count?

mod scaling {
    use super::*;

    #[divan::bench(args = RULE_COUNTS, max_time = 5)]
    fn is_match_en(bencher: Bencher, size: usize) {
        let table = wrap_table(ProcessType::None, build_literal_map("en", size, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.is_match(line));
            }
        });
    }

    #[divan::bench(args = RULE_COUNTS, max_time = 5)]
    fn is_match_cn(bencher: Bencher, size: usize) {
        let table = wrap_table(ProcessType::None, build_literal_map("cn", size, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = CN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.is_match(line));
            }
        });
    }

    #[divan::bench(args = RULE_COUNTS, max_time = 5)]
    fn process_en(bencher: Bencher, size: usize) {
        let table = wrap_table(ProcessType::None, build_literal_map("en", size, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }

    #[divan::bench(args = RULE_COUNTS, max_time = 5)]
    fn process_cn(bencher: Bencher, size: usize) {
        let table = wrap_table(ProcessType::None, build_literal_map("cn", size, true));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = CN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }
}

// ── Rule Complexity
// ──────────────────────────────────────────────────────────────
// Question: How do rule shape and mixed-script patterns affect throughput?

mod rule_complexity {
    use super::*;

    const SHAPES: &[&str] = &[
        "literal",
        "and",
        "not",
        "or",
        "word_boundary",
        "deep_and",
        "deep_not",
        "mixed_ops",
    ];

    #[divan::bench(args = SHAPES, max_time = 5)]
    fn shape_is_match(bencher: Bencher, shape: &str) {
        let table = wrap_table(
            ProcessType::None,
            build_shaped_map("en", DEFAULT_RULE_COUNT, shape),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.is_match(line));
            }
        });
    }

    #[divan::bench(args = SHAPES, max_time = 5)]
    fn shape_process(bencher: Bencher, shape: &str) {
        let table = wrap_table(
            ProcessType::None,
            build_shaped_map("en", DEFAULT_RULE_COUNT, shape),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = EN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.process(line));
            }
        });
    }

    #[divan::bench(args = RULE_COUNTS, max_time = 5)]
    fn mixed_scripts(bencher: Bencher, size: usize) {
        let table = wrap_table(ProcessType::None, build_mixed_script_map(size));
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = CN_HAYSTACK;
        bencher.counter(BytesCount::new(haystack.len())).bench(|| {
            for line in haystack.lines() {
                let _ = black_box(matcher.is_match(line));
            }
        });
    }
}

// ── Hit Density ───────────────────────────────────────────────────────────
// These cases isolate callback/rule-evaluation overhead that miss-oriented
// throughput benchmarks do not expose. `process_into` removes output-vector
// allocation from the measurement while retaining result construction.

mod hit_density {
    use std::collections::HashMap;

    use super::*;

    const HAYSTACK: &str = "needle needle needle needle needle needle needle needle";

    fn literal_table() -> HashMap<ProcessType, HashMap<u32, String>> {
        wrap_table(ProcessType::None, HashMap::from([(1, "needle".to_owned())]))
    }

    #[divan::bench(max_time = 5)]
    fn direct_literal_process_into(bencher: Bencher) {
        let matcher = SimpleMatcher::new(&literal_table()).unwrap();
        let mut results = Vec::new();
        bencher
            .counter(BytesCount::new(HAYSTACK.len()))
            .bench_local(|| {
                results.clear();
                matcher.process_into(HAYSTACK, &mut results);
                black_box(results.len())
            });
    }

    #[divan::bench(max_time = 5)]
    fn direct_bitmask_and_process_into(bencher: Bencher) {
        const BATCH_SIZE: usize = 100;
        let table = wrap_table(
            ProcessType::None,
            HashMap::from([(1, "needle&thread&haystack".to_owned())]),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let haystack = "needle thread haystack needle thread haystack needle thread haystack";
        let mut results = Vec::new();
        bencher
            .counter(BytesCount::new(haystack.len() * BATCH_SIZE))
            .bench_local(|| {
                for _ in 0..BATCH_SIZE {
                    results.clear();
                    matcher.process_into(haystack, &mut results);
                    black_box(results.len());
                }
            });
    }

    #[divan::bench(max_time = 5)]
    fn duplicate_entries_process_into(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            (1..=1_000).map(|id| (id, "needle".to_owned())).collect(),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let mut results = Vec::new();
        bencher
            .counter(BytesCount::new(HAYSTACK.len()))
            .bench_local(|| {
                results.clear();
                matcher.process_into(HAYSTACK, &mut results);
                black_box(results.len())
            });
    }

    #[divan::bench(max_time = 5)]
    fn boundary_process_into(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            HashMap::from([(1, r"\bneedle\b".to_owned())]),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let mut results = Vec::new();
        bencher
            .counter(BytesCount::new(HAYSTACK.len()))
            .bench_local(|| {
                results.clear();
                matcher.process_into(HAYSTACK, &mut results);
                black_box(results.len())
            });
    }

    #[divan::bench(max_time = 5)]
    fn and_not_process_into(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            HashMap::from([(1, "needle&needle~blocked".to_owned())]),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let mut results = Vec::new();
        bencher
            .counter(BytesCount::new(HAYSTACK.len()))
            .bench_local(|| {
                results.clear();
                matcher.process_into(HAYSTACK, &mut results);
                black_box(results.len())
            });
    }
}

// ── Text Length
// ──────────────────────────────────────────────────────────────────
// Question: How does input text length affect per-call latency?

mod text_length {
    use super::*;

    const SHORT_TEXTS: &[&str] = &["hello", "test", "a b c", "matcher"];

    #[divan::bench(max_time = 5)]
    fn short_is_match(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        bencher.bench(|| {
            for text in SHORT_TEXTS {
                let _ = black_box(matcher.is_match(text));
            }
        });
    }

    #[divan::bench(max_time = 5)]
    fn short_process(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        bencher.bench(|| {
            for text in SHORT_TEXTS {
                let _ = black_box(matcher.process(text));
            }
        });
    }

    #[divan::bench(max_time = 5)]
    fn long_is_match(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        bencher
            .counter(BytesCount::new(EN_HAYSTACK.len()))
            .bench(|| {
                let _ = black_box(matcher.is_match(EN_HAYSTACK));
            });
    }

    #[divan::bench(max_time = 5)]
    fn long_process(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        bencher
            .counter(BytesCount::new(EN_HAYSTACK.len()))
            .bench(|| {
                let _ = black_box(matcher.process(EN_HAYSTACK));
            });
    }
}

// ── Batch (sequential vs rayon)
// ─────────────────────────────────────────────────────
// Question: What is the throughput multiplier from rayon parallelism?

#[cfg(feature = "rayon")]
mod batch {
    use super::*;

    #[divan::bench(max_time = 5)]
    fn sequential_is_match_en(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let lines: Vec<&str> = EN_HAYSTACK.lines().collect();
        bencher
            .counter(BytesCount::new(EN_HAYSTACK.len()))
            .bench(|| {
                let results: Vec<bool> = lines.iter().map(|l| matcher.is_match(l)).collect();
                black_box(results)
            });
    }

    #[divan::bench(max_time = 5)]
    fn batch_is_match_en(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let lines: Vec<&str> = EN_HAYSTACK.lines().collect();
        bencher
            .counter(BytesCount::new(EN_HAYSTACK.len()))
            .bench(|| black_box(matcher.batch_is_match(&lines)));
    }

    #[divan::bench(max_time = 5)]
    fn sequential_is_match_cn(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("cn", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let lines: Vec<&str> = CN_HAYSTACK.lines().collect();
        bencher
            .counter(BytesCount::new(CN_HAYSTACK.len()))
            .bench(|| {
                let results: Vec<bool> = lines.iter().map(|l| matcher.is_match(l)).collect();
                black_box(results)
            });
    }

    #[divan::bench(max_time = 5)]
    fn batch_is_match_cn(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("cn", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let lines: Vec<&str> = CN_HAYSTACK.lines().collect();
        bencher
            .counter(BytesCount::new(CN_HAYSTACK.len()))
            .bench(|| black_box(matcher.batch_is_match(&lines)));
    }

    #[divan::bench(max_time = 5)]
    fn sequential_process_en(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let lines: Vec<&str> = EN_HAYSTACK.lines().collect();
        bencher
            .counter(BytesCount::new(EN_HAYSTACK.len()))
            .bench(|| {
                let results: Vec<Vec<_>> = lines.iter().map(|l| matcher.process(l)).collect();
                black_box(results)
            });
    }

    #[divan::bench(max_time = 5)]
    fn batch_process_en(bencher: Bencher) {
        let table = wrap_table(
            ProcessType::None,
            build_literal_map("en", DEFAULT_RULE_COUNT, true),
        );
        let matcher = SimpleMatcher::new(&table).unwrap();
        let lines: Vec<&str> = EN_HAYSTACK.lines().collect();
        bencher
            .counter(BytesCount::new(EN_HAYSTACK.len()))
            .bench(|| black_box(matcher.batch_process(&lines)));
    }
}

fn main() {
    divan::main()
}
