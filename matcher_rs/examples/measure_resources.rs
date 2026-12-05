//! Single-process resource fixture. Run the built executable under
//! `/usr/bin/time -l` on macOS or `/usr/bin/time -v` on Linux for peak RSS.
//!
//! Usage: `measure_resources [rule_count] [query_threads]`.
//! A thread count of zero measures construction only.

#[path = "../benches/common/mod.rs"]
mod common;

use std::{env, hint::black_box, thread, time::Instant};

use matcher_rs::SimpleMatcher;

fn main() {
    let mut args = env::args().skip(1);
    let rules = args
        .next()
        .map_or(100_000, |value| value.parse::<usize>().expect("rule count"));
    let threads = args
        .next()
        .map_or(0, |value| value.parse::<usize>().expect("thread count"));
    assert!(rules >= 4, "at least four rules are needed for the fixture");
    assert!(
        args.next().is_none(),
        "expected only rule count and thread count"
    );

    let table = common::build_multi_process_table(rules);
    let start = Instant::now();
    let matcher = SimpleMatcher::new(&table).unwrap();
    let build_ns = start.elapsed().as_nanos();
    drop(table);
    let heap_bytes = matcher.heap_bytes();

    let start = Instant::now();
    let matches = thread::scope(|scope| {
        let matcher = &matcher;
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(move || {
                    let mut output = Vec::new();
                    let mut matches = 0;
                    for text in [common::EN_HAYSTACK, common::CN_HAYSTACK] {
                        for line in text.lines() {
                            output.clear();
                            matcher.process_into(black_box(line), &mut output);
                            matches += black_box(output.len());
                        }
                    }
                    matches
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .sum::<usize>()
    });
    let query_ns = start.elapsed().as_nanos();
    println!("rules,threads,build_ns,heap_bytes,query_ns,matches");
    println!("{rules},{threads},{build_ns},{heap_bytes},{query_ns},{matches}");
}
