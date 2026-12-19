//! Measure requested Rust heap usage for one phase in a fresh process.
//!
//! Run the built example under `time -l` on macOS or `time -v` on Linux
//! with `--rss` to measure whole-process peaks without heap instrumentation.

use std::{env, hint::black_box, sync::Barrier, thread};

use dhat::{HeapStats, Profiler};
use matcher_rs::{ProcessType, SimpleMatcher, SimpleResult};

#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;

#[derive(Clone, Copy)]
enum Scenario {
    Dictionary,
    DenseDictionary,
    Delete,
    RomanizeEarly,
    RomanizeLate,
}

impl Scenario {
    fn build(
        self,
        rules: u32,
        adaptive: bool,
        states: State,
        literal_queries: bool,
        fixed_plan: bool,
    ) -> SimpleMatcher {
        let mut builder = SimpleMatcher::builder();
        if fixed_plan {
            builder = builder.with_fixed_plan();
        }
        if adaptive {
            builder = builder.with_adaptive_literal_proofs();
        }
        builder = match states {
            State::Dense => builder,
            State::Sparse => builder.with_sparse_state(),
            State::Adaptive => builder.with_adaptive_state(),
        };
        if literal_queries {
            builder = builder.with_compiled_literal_queries();
        }
        for id in 0..rules {
            builder = match self {
                Self::Dictionary
                | Self::DenseDictionary
                | Self::RomanizeEarly
                | Self::RomanizeLate => builder.add_word(
                    match self {
                        Self::RomanizeEarly | Self::RomanizeLate => ProcessType::ROMANIZE,
                        _ if id % 2 == 0 => ProcessType::NONE,
                        _ => ProcessType::NORMALIZE,
                    },
                    id,
                    format!("word-{id:06}!"),
                ),
                Self::Delete => builder.add_word(ProcessType::DELETE, id, "ab"),
            };
        }
        builder.build().unwrap()
    }

    fn input(self, rules: u32) -> String {
        match self {
            Self::Dictionary => format!("{}word-{:06}!", "中文 Text ".repeat(1_024), rules - 1),
            Self::RomanizeEarly => format!("word-000000! {}", "中".repeat(512)),
            Self::RomanizeLate => format!("{}word-{:06}!", "中".repeat(512), rules - 1),
            Self::DenseDictionary => {
                use std::fmt::Write;
                let mut text = String::new();
                for id in 0..rules {
                    write!(&mut text, "word-{id:06}! ").unwrap();
                }
                text
            }
            Self::Delete => "a-b ".repeat(2_048),
        }
    }

    fn small_input(self, rules: u32) -> String {
        match self {
            Self::Dictionary | Self::DenseDictionary | Self::RomanizeEarly | Self::RomanizeLate => {
                format!("word-{:06}!", rules - 1)
            }
            Self::Delete => "a-b".to_owned(),
        }
    }

    fn expected(self, rules: u32) -> usize {
        match self {
            Self::Dictionary => 1,
            Self::Delete | Self::DenseDictionary => rules as usize,
            Self::RomanizeEarly | Self::RomanizeLate => 1,
        }
    }
}

#[derive(Clone, Copy)]
enum State {
    Dense,
    Sparse,
    Adaptive,
}

#[derive(Clone, Copy)]
enum Query {
    Exists,
    All,
    First,
}

impl Query {
    fn run<'a>(
        self,
        matcher: &'a SimpleMatcher,
        input: &str,
        output: &mut Vec<SimpleResult<'a>>,
    ) -> usize {
        let input = black_box(input);
        black_box(match self {
            Self::Exists => usize::from(matcher.is_match(input)),
            Self::All => {
                output.clear();
                matcher.process_into(input, output);
                output.len()
            }
            Self::First => usize::from(matcher.find_first_match(input).is_some()),
        })
    }
}

enum QueryPhase<'a> {
    Cold,
    Warm,
    AfterLarge { input: &'a str, hits: usize },
}

fn query_stats(
    matcher: &SimpleMatcher,
    input: &str,
    workers: usize,
    query: Query,
    expected_hits: usize,
    phase: QueryPhase<'_>,
    rss_only: bool,
) -> Option<HeapStats> {
    let expected = match query {
        Query::All => expected_hits,
        _ => usize::from(expected_hits != 0),
    };
    let step = Barrier::new(workers + 1);
    thread::scope(|scope| {
        for _ in 0..workers {
            let step = &step;
            let phase = &phase;
            scope.spawn(move || {
                let mut output = Vec::new();
                let warm_matches = matches!(phase, QueryPhase::Warm)
                    .then(|| query.run(matcher, input, &mut output));
                step.wait();
                step.wait();
                let matches = query.run(matcher, input, &mut output);
                let tail_matches = match phase {
                    QueryPhase::AfterLarge { input, hits } => {
                        // Release caller-owned results to isolate retained
                        // matcher scratch.
                        drop(std::mem::take(&mut output));
                        Some((query.run(matcher, input, &mut output), *hits))
                    }
                    _ => None,
                };
                // Keep the thread-local state and its output allocated until
                // the main thread has read the retained heap.
                step.wait();
                step.wait();
                assert_eq!(matches, expected);
                assert!(warm_matches.is_none_or(|matches| matches == expected));
                assert!(tail_matches.is_none_or(|(matches, hits)| matches == hits));
            });
        }
        step.wait();
        let profiler = (!rss_only).then(|| Profiler::builder().testing().build());
        step.wait();
        step.wait();
        let stats = profiler.as_ref().map(|_| HeapStats::get());
        drop(profiler);
        step.wait();
        stats
    })
}

fn main() {
    let mut args = env::args().skip(1);
    let scenario = match args.next().as_deref() {
        Some("dictionary") => Scenario::Dictionary,
        Some("dense-dictionary") => Scenario::DenseDictionary,
        Some("delete") => Scenario::Delete,
        Some("romanize-early") => Scenario::RomanizeEarly,
        Some("romanize-late") => Scenario::RomanizeLate,
        _ => panic!(
            "expected scenario: dictionary, dense-dictionary, delete, romanize-early or romanize-late"
        ),
    };
    let phase = args
        .next()
        .expect("expected phase: build, cold, warm or tail");
    let rules: u32 = args
        .next()
        .expect("rule count")
        .parse()
        .expect("rule count");
    assert!(rules != 0, "at least one rule is required");
    let workers: usize = args
        .next()
        .expect("worker count")
        .parse()
        .expect("worker count");
    let query = match args.next().as_deref() {
        Some("exists") => Query::Exists,
        Some("all") => Query::All,
        Some("first") => Query::First,
        _ => panic!("expected query: exists, all or first"),
    };
    let mut adaptive = false;
    let mut rss_only = false;
    let mut states = State::Dense;
    let mut literal_queries = false;
    let mut fixed_plan = false;
    for arg in args {
        match arg.as_str() {
            "--adaptive" => adaptive = true,
            "--rss" => rss_only = true,
            "--sparse-state" => states = State::Sparse,
            "--adaptive-state" => states = State::Adaptive,
            "--literal-queries" => literal_queries = true,
            "--fixed-plan" => fixed_plan = true,
            _ => panic!("unknown option: {arg}"),
        }
    }

    let (index_bytes, stats) = match phase.as_str() {
        "build" => {
            assert_eq!(workers, 0, "construction has zero query workers");
            let profiler = (!rss_only).then(|| Profiler::builder().testing().build());
            let matcher = scenario.build(rules, adaptive, states, literal_queries, fixed_plan);
            let bytes = matcher.index_heap_bytes();
            let stats = profiler.as_ref().map(|_| HeapStats::get());
            (bytes, stats)
        }
        "cold" | "warm" | "tail" => {
            assert_ne!(workers, 0, "querying requires workers");
            let matcher = scenario.build(rules, adaptive, states, literal_queries, fixed_plan);
            let input = scenario.input(rules);
            let small = scenario.small_input(rules);
            let query_phase = match phase.as_str() {
                "cold" => QueryPhase::Cold,
                "warm" => QueryPhase::Warm,
                _ => QueryPhase::AfterLarge {
                    input: &small,
                    hits: match (scenario, query) {
                        (Scenario::Delete, Query::All) => rules as usize,
                        _ => 1,
                    },
                },
            };
            let stats = query_stats(
                &matcher,
                &input,
                workers,
                query,
                scenario.expected(rules),
                query_phase,
                rss_only,
            );
            (matcher.index_heap_bytes(), stats)
        }
        _ => panic!("expected phase: build, cold, warm or tail"),
    };
    println!("index_heap_bytes\tretained_bytes\tpeak_bytes\tallocation_count\tallocated_bytes");
    if let Some(stats) = stats {
        println!(
            "{index_bytes}\t{}\t{}\t{}\t{}",
            stats.curr_bytes, stats.max_bytes, stats.total_blocks, stats.total_bytes
        );
    } else {
        println!("{index_bytes}\tNA\tNA\tNA\tNA");
    }
}
