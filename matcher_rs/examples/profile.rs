//! Profile one verified benchmark workload.
#[path = "../benches/suite/runner.rs"]
mod runner;

use matcher_rs::Matcher;
use std::{
    hint::black_box,
    time::{Duration, Instant},
};
struct Cpu(Duration);
impl runner::Profiler for Cpu {
    #[inline(never)]
    fn query(&self, run: &mut dyn FnMut() -> usize) {
        black_box(run());
        let start = Instant::now();
        while start.elapsed() < self.0 {
            for _ in 0..8 {
                black_box(run());
            }
        }
    }

    fn build(&self, build: &dyn Fn() -> Matcher) -> Matcher {
        let mut matcher = build();
        let mut elapsed = Duration::ZERO;
        while elapsed < self.0 {
            drop(matcher);
            let start = Instant::now();
            matcher = black_box(build());
            elapsed += start.elapsed();
        }
        matcher
    }
}

fn main() {
    if cfg!(feature = "instrumentation") {
        eprintln!("profiling requires instrumentation disabled");
        std::process::exit(2);
    }
    let mut args = std::env::args().skip(1);
    let case = args.next().expect("expected [suite/]case");
    let query = args.next().expect("expected query");
    let seconds = args
        .next()
        .map_or(3, |s| s.parse().expect("invalid duration"));
    assert!(
        seconds > 0 && args.next().is_none(),
        "usage: profile [suite/]case query [seconds]"
    );
    runner::run(
        runner::Tier::Full,
        Some(case),
        Some((query, &Cpu(Duration::from_secs(seconds)))),
        Default::default(),
    );
}
