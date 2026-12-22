//! Compare single-query latency, serial batches and explicit parallel batches.
#[path = "corpus/fixtures.rs"]
mod corpus;
#[path = "corpus/proof.rs"]
mod proof;

use std::{hint::black_box, time::Instant};

use matcher_rs::Matcher;
use rayon::ThreadPool;

fn ns_per_doc<T>(run: impl Fn() -> T, docs: usize) -> f64 {
    let sample = |cycles| {
        let start = Instant::now();
        for _ in 0..cycles {
            black_box(run());
        }
        start.elapsed()
    };
    let mut cycles = 1usize;
    while sample(cycles).as_millis() < 2 && cycles < 1 << 20 {
        cycles *= 2;
    }
    let mut samples = [0.0; 5];
    for value in &mut samples {
        *value = sample(cycles).as_nanos() as f64 / (cycles as f64 * docs as f64);
    }
    samples.sort_unstable_by(f64::total_cmp);
    samples[2]
}

struct Pools {
    one: ThreadPool,
    workers: ThreadPool,
}

fn compare<'a, T>(
    case: &str,
    docs: &[&'a str],
    query: &str,
    pools: &Pools,
    single: impl Fn(&'a str) -> T,
    serial: impl Fn() -> Vec<T>,
    parallel: impl Fn() -> Vec<T> + Sync,
) {
    let single_ns = ns_per_doc(
        || {
            for &doc in docs {
                black_box(single(black_box(doc)));
            }
        },
        docs.len(),
    );
    let docs = docs.len();
    let serial_ns = ns_per_doc(serial, docs);
    let one_ns = pools.one.install(|| ns_per_doc(&parallel, docs));
    let parallel_ns = pools.workers.install(|| ns_per_doc(&parallel, docs));
    let speedup = serial_ns / parallel_ns;
    println!(
        "{case}\t{docs}\t{query}\t{}\t{single_ns:.2}\t{:.0}\t{:.0}\t{:.0}\t{speedup:.3}\t{:.3}",
        pools.workers.current_num_threads(),
        1e9 / serial_ns,
        1e9 / one_ns,
        1e9 / parallel_ns,
        speedup / pools.workers.current_num_threads() as f64,
    );
}

fn queries(case: &str, matcher: &Matcher, docs: &[&str], pools: &Pools) {
    compare(
        case,
        docs,
        "is_match",
        pools,
        |doc| matcher.is_match(doc),
        || matcher.batch_is_match(black_box(docs)),
        || matcher.par_batch_is_match(black_box(docs)),
    );
    compare(
        case,
        docs,
        "match_ids",
        pools,
        |doc| matcher.match_ids(doc),
        || matcher.batch_match_ids(black_box(docs)),
        || matcher.par_batch_match_ids(black_box(docs)),
    );
    compare(
        case,
        docs,
        "find_any",
        pools,
        |doc| matcher.find_any(doc),
        || matcher.batch_find_any(black_box(docs)),
        || matcher.par_batch_find_any(black_box(docs)),
    );
    compare(
        case,
        docs,
        "find",
        pools,
        |doc| matcher.find(doc),
        || matcher.batch_find(black_box(docs)),
        || matcher.par_batch_find(black_box(docs)),
    );
    compare(
        case,
        docs,
        "find_all",
        pools,
        |doc| matcher.find_all(doc),
        || matcher.batch_find_all(black_box(docs)),
        || matcher.par_batch_find_all(black_box(docs)),
    );
}

fn main() {
    let count = std::env::var("RAYON_NUM_THREADS").map_or(4, |value| {
        value
            .parse::<usize>()
            .expect("RAYON_NUM_THREADS must be a positive integer")
    });
    assert!(count > 0, "RAYON_NUM_THREADS must be positive");
    let one = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    let workers = rayon::ThreadPoolBuilder::new()
        .num_threads(count)
        .build()
        .unwrap();
    let pools = Pools { one, workers };
    let filters = [
        "en-long-literal-1024",
        "zh-short-literal-4096",
        "mixed-short-literal-2048",
        "mixed-medium-literal-2048",
        "mixed-long-literal-2048",
        "bank-compound",
    ]
    .map(str::to_owned)
    .to_vec();
    let options = corpus::Options::suite(false, false, filters);
    println!(
        "case\tdocs\tquery\tworkers\tsingle_ns_per_doc\tserial_batch_docs_per_s\tparallel1_docs_per_s\tparallel_docs_per_s\tspeedup_vs_serial_batch\tefficiency"
    );
    for case in corpus::cases(&options) {
        let matcher = case
            .rules
            .iter()
            .fold(Matcher::builder(), |builder, (transform, id, word)| {
                builder.add_expression(*id, *transform, word)
            })
            .build()
            .expect("valid benchmark rules");
        let source: Vec<_> = case.documents.lines().collect();
        assert!(!source.is_empty());
        for size in [32, 512, 2048] {
            let docs: Vec<_> = source.iter().copied().cycle().take(size).collect();
            pools.workers.install(|| proof::validate(&matcher, &docs));
            queries(case.name, &matcher, &docs, &pools);
        }
    }
}
