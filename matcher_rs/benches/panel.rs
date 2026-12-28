//! Five rule families × five sources × five single-document queries.
//! Prepare the pinned dev data with `python3 scripts/perf/prepare_bench.py`.
//! Run `cargo bench --locked -p matcher_rs --bench panel -- --help`.
#[path = "common/dictionary.rs"]
mod dictionary;
#[path = "panel/fixtures.rs"]
mod fixtures;
#[path = "corpus/proof.rs"]
mod proof;
#[path = "corpus/timing.rs"]
#[allow(dead_code)] // Only the suite uses batch timing.
mod timing;

use dictionary::Dictionary;
use matcher_rs::RuleKind;
use std::{hint::black_box, time::Instant};

const GROUPS: [&str; 5] = ["route", "route-t7", "route-t15", "alarm", "both"];
const SOURCES: [&str; 5] = ["meal", "hotel", "request", "banking77", "paragraph"];
const APIS: [&str; 5] = [
    "is_match",
    "find_any",
    "match_ids_into",
    "find",
    "find_all_into",
];

// Keep the Callgrind collection boundary outside setup, verification, warmup,
// clocks and printing. One call corresponds to one output row.
#[inline(never)]
fn measure_panel(run: &mut dyn FnMut() -> usize, repeat: usize) -> usize {
    let mut total = 0;
    for _ in 0..repeat {
        total += black_box(run());
    }
    total
}

// Dump after this wrapper, using --toggle-collect on measure_panel only.
// Callgrind accepts a single trigger per function.
#[inline(never)]
fn time_panel(run: &mut dyn FnMut() -> usize, repeat: usize, expected: usize) -> u128 {
    let start = Instant::now();
    let total = measure_panel(run, repeat);
    let ns = start.elapsed().as_nanos();
    assert_eq!(total, expected * repeat);
    ns
}

fn select(values: &mut Vec<&str>, filter: String) {
    values.retain(|&value| value == filter);
    assert!(
        !values.is_empty(),
        "invalid or conflicting filter: {filter}"
    );
}

fn main() {
    let mut groups = GROUPS.to_vec();
    let mut sources = SOURCES.to_vec();
    let mut apis = APIS.to_vec();
    let mut rounds = 1usize;
    let mut repeat = 32usize;
    let mut reverse = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .unwrap_or_else(|| panic!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--bench" => (),
            "--group" => select(&mut groups, value()),
            "--source" => select(&mut sources, value()),
            "--api" => select(&mut apis, value()),
            "--rounds" => rounds = value().parse().expect("--rounds N"),
            "--repeat" => repeat = value().parse().expect("--repeat N"),
            "--reverse" => reverse = true,
            "--help" => {
                println!(
                    "panel [--group NAME] [--source NAME] [--api NAME] [--rounds N] [--repeat N] [--reverse]\n\
                    groups {GROUPS:?}\nsources {SOURCES:?}\napis {APIS:?}\n\
                    Default: one round of 32 batches. Reverse changes cell order only."
                );
                return;
            }
            _ => panic!("unknown option: {arg}"),
        }
    }
    assert!(rounds > 0 && repeat > 0);
    if reverse {
        groups.reverse();
        sources.reverse();
        apis.reverse();
    }
    println!(
        "group\tsource\tapi\trules\tdocs\tbytes\tshort\tmatching\thits\tsignature\tround\trepeat\tns"
    );
    for group in groups {
        let rules = fixtures::rules(group);
        let dict = Dictionary {
            kind: RuleKind::Expression,
            rules: &rules,
        };
        let matcher = dict.build();
        let dictionary = dict.verify(&matcher);
        for &source in &sources {
            let strings = fixtures::documents(source);
            let docs: Vec<_> = strings.iter().map(String::as_str).collect();
            let short = docs.iter().filter(|doc| doc.len() <= 128).count();

            // All five APIs share one canonical proof. This checks find_any
            // against the full ID set without prescribing a winning ID.
            let stats = proof::validate(&matcher, &docs);
            let signature = stats.comparison(dictionary);
            for &api in &apis {
                let expected = match api {
                    "match_ids_into" | "find_all_into" => stats.hits,
                    _ => stats.matching_docs,
                };
                let mut found = false;
                timing::serial(
                    &mut |name, run| {
                        if name != api {
                            return;
                        }
                        found = true;
                        assert_eq!(run(), expected);
                        for round in 1..=rounds {
                            let ns = time_panel(run, repeat, expected);
                            println!(
                                "{group}\t{source}\t{api}\t{}\t{}\t{}\t{short}\t{}\t{}\t{signature:016x}\t{round}\t{repeat}\t{ns}",
                                rules.len(),
                                docs.len(),
                                stats.bytes,
                                stats.matching_docs,
                                stats.hits,
                            );
                        }
                    },
                    &matcher,
                    &docs,
                );
                assert!(found, "missing timer for {api}");
            }
        }
    }
}
