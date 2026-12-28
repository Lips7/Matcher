//! Profile one verified benchmark workload.
#[path = "suite/runner.rs"]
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

// A parent process interleaves two warmed executables on the same CPU.
// One input line requests a fixed number of passes. Zero ends sampling
// and lets the runner finish validating the fixture before reporting it.
struct Paired;

fn sample<T>(mut run: impl FnMut() -> T) {
    println!("ready");
    for line in std::io::stdin().lines() {
        let passes: usize = line.unwrap().parse().expect("expected pass count");
        if passes == 0 {
            break;
        }
        let start = Instant::now();
        for _ in 0..passes {
            black_box(run());
        }
        println!("{}", start.elapsed().as_nanos());
    }
}

impl runner::Profiler for Paired {
    fn query(&self, run: &mut dyn FnMut() -> usize) {
        black_box(run());
        sample(run);
    }

    fn build(&self, build: &dyn Fn() -> Matcher) -> Matcher {
        let matcher = build();
        sample(build);
        matcher
    }

    fn verified(&self, units: usize, proof: u64) {
        println!("{units} {proof:016x}");
    }
}

fn main() {
    let mut args = std::env::args().skip(1).filter(|arg| arg != "--bench");
    let case = args.next().expect("expected [suite/]case");
    let query = args.next().expect("expected query");
    let duration = args.next();
    assert!(
        args.next().is_none(),
        "usage: profile [suite/]case query [seconds|--paired]"
    );
    let cpu;
    let profiler: &dyn runner::Profiler = match duration.as_deref() {
        Some("--paired") => &Paired,
        other => {
            let seconds = other.map_or(3, |s| s.parse().expect("invalid duration"));
            assert!(seconds > 0);
            cpu = Cpu(Duration::from_secs(seconds));
            &cpu
        }
    };
    runner::run(
        runner::Tier::Full,
        Some(case),
        Some((query, profiler)),
        Default::default(),
    );
}
