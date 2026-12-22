#[path = "common/build.rs"]
mod build;
#[path = "corpus/fixtures.rs"]
mod fixtures;
#[path = "corpus/pinned.rs"]
mod pinned;
#[path = "corpus/proof.rs"]
mod proof;
#[path = "corpus/timing.rs"]
mod timing;

use std::{env, hint::black_box, time::Instant};

use matcher_rs::Matcher;

fn parse() -> (fixtures::Options, bool, bool) {
    let mut holdout = false;
    let mut verify_only = false;
    let mut allow_custom_data = false;
    let mut large = false;
    let mut filters = Vec::new();
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--bench" => (),
            "--holdout" => holdout = true,
            "--verify-only" => verify_only = true,
            "--allow-custom-data" => allow_custom_data = true,
            "--large" => large = true,
            "--help" => {
                println!(
                    "corpus [--holdout] [--large] [--verify-only] [--allow-custom-data] [case substring ...]"
                );
                std::process::exit(0);
            }
            _ if arg.starts_with('-') => panic!("unknown option: {arg}"),
            _ => filters.push(arg),
        }
    }
    (
        fixtures::Options::suite(holdout, large, filters),
        verify_only,
        allow_custom_data,
    )
}

fn build(case: &fixtures::Case) -> Matcher {
    case.rules
        .iter()
        .fold(Matcher::builder(), |builder, (transform, id, word)| {
            builder.add_expression(*id, *transform, word)
        })
        .build()
        .expect("valid corpus rules")
}

struct Times {
    median: f64,
    min: f64,
    max: f64,
    samples: usize,
}

fn sample(cycles: usize, run: &mut dyn FnMut() -> usize) -> u128 {
    let start = Instant::now();
    for _ in 0..cycles {
        black_box(run());
    }
    start.elapsed().as_nanos()
}

fn measure(docs: usize, run: &mut dyn FnMut() -> usize) -> Times {
    let mut cycles = 1;
    while sample(cycles, run) < 20_000_000 {
        cycles *= 2;
    }
    let mut samples = [0.0; 5];
    for value in &mut samples {
        *value = sample(cycles, run) as f64 / (cycles as f64 * docs as f64);
    }
    samples.sort_unstable_by(f64::total_cmp);
    Times {
        median: samples[2],
        min: samples[0],
        max: samples[4],
        samples: samples.len(),
    }
}

fn main() {
    let (options, verify_only, allow_custom_data) = parse();
    let cases = fixtures::cases(&options);
    assert!(!cases.is_empty(), "no corpus cases selected");
    let parallel = if cfg!(feature = "parallel") {
        "enabled"
    } else {
        "disabled"
    };

    if verify_only {
        println!("split\tcase\tdocs\tbytes\tmatching_docs\thits\tproof");
    } else {
        println!(
            "case\tsplit\trule_count\tparallel\tquery\tdocs\tbytes\tmatching_docs\thits\tproof\tbuild_ns\theap_bytes\tmedian_ns_per_doc\tmin_ns_per_doc\tmax_ns_per_doc\tsamples"
        );
    }
    // Keep one matcher alive at a time, including during validation and timing.
    for case in cases {
        let (matcher, build_ns) = if verify_only {
            (build(&case), 0)
        } else {
            let (matcher, samples) = build::measure(|| build(&case));
            (matcher, samples[2])
        };
        let heap = matcher.heap_bytes();
        let docs: Vec<_> = case.documents.lines().collect();
        assert!(!docs.is_empty(), "empty corpus: {}", case.name);
        let stats = proof::validate(&matcher, &docs);
        let record = pinned::record(options.partition, case.name, docs.len(), &stats);
        if !allow_custom_data {
            pinned::check(&record);
        }
        if verify_only {
            println!("{}", record);
            continue;
        }
        let mut measure = |query: &str, run: &mut dyn FnMut() -> usize| {
            let times = measure(docs.len(), run);
            println!(
                "{}\t{}\t{}\t{parallel}\t{query}\t{}\t{}\t{}\t{}\t{:016x}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{}",
                case.name,
                options.partition,
                case.rules.len(),
                docs.len(),
                stats.bytes,
                stats.matching_docs,
                stats.hits,
                stats.fingerprint,
                build_ns,
                heap,
                times.median,
                times.min,
                times.max,
                times.samples,
            );
        };
        timing::serial(&mut measure, &matcher, &docs);
        timing::batch(&mut measure, &matcher, &docs);
        #[cfg(feature = "parallel")]
        timing::parallel_batch(&mut measure, &matcher, &docs);
    }
}
