//! Profile one verified benchmark workload.
#[path = "../benches/suite/runner.rs"]
mod runner;

fn main() {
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
        Some((query, std::time::Duration::from_secs(seconds))),
    );
}
