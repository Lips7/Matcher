#[path = "batch/fixtures.rs"]
#[allow(dead_code)]
mod batch_fixtures;
#[path = "corpus/fixtures.rs"]
#[allow(dead_code)]
mod corpus;
#[path = "matrix/fixtures.rs"]
#[allow(dead_code)]
mod matrix;
#[path = "matrix/outcome.rs"]
mod outcome;
#[path = "corpus/proof.rs"]
mod proof;
#[path = "suite/shapes.rs"]
mod shapes;
#[path = "corpus/timing.rs"]
#[allow(dead_code)]
mod timing;
#[path = "suite/transforms.rs"]
mod transforms;

use std::{
    hint::black_box,
    sync::OnceLock,
    time::{Duration, Instant},
};

use matcher_rs::{ProcessType, SimpleMatcher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    Quick,
    Standard,
    Full,
}

static TIER: OnceLock<Tier> = OnceLock::new();

fn tier() -> Tier {
    *TIER.get().expect("tier initialized")
}

fn parse() -> Tier {
    let mut args = std::env::args().skip(1);
    let mut tier = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => (),
            "--tier" => {
                assert!(tier.is_none(), "duplicate --tier");
                tier = Some(match args.next().as_deref() {
                    Some("quick") => Tier::Quick,
                    Some("standard") => Tier::Standard,
                    Some("full") => Tier::Full,
                    _ => panic!("--tier requires quick, standard, or full"),
                });
            }
            "--help" => {
                println!("suite [--tier quick|standard|full]");
                std::process::exit(0);
            }
            _ => panic!("unknown option: {arg}"),
        }
    }
    tier.unwrap_or(Tier::Standard)
}

fn sample(iterations: usize, run: &mut impl FnMut() -> usize) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(run());
    }
    start.elapsed()
}

fn bench(suite: &str, case: &str, query: &str, proof: u64, run: impl FnMut() -> usize) {
    bench_docs(suite, case, query, proof, 1, run);
}

fn bench_docs(
    suite: &str,
    case: &str,
    query: &str,
    proof: u64,
    docs: usize,
    mut run: impl FnMut() -> usize,
) {
    let target = Duration::from_millis(match tier() {
        Tier::Quick => 1,
        Tier::Standard => 2,
        Tier::Full => 4,
    });
    let mut iterations = 1;
    while sample(iterations, &mut run) < target && iterations < 1 << 24 {
        iterations *= 2;
    }
    let mut samples = [0.0; 5];
    for value in &mut samples {
        *value =
            sample(iterations, &mut run).as_secs_f64() * 1e9 / (iterations as f64 * docs as f64);
    }
    samples.sort_unstable_by(f64::total_cmp);
    println!("{suite}\t{case}\t{query}\t{:.2}\t{proof:016x}", samples[2]);
}

fn build_timed(rules: &[(ProcessType, u32, String)]) -> (SimpleMatcher, u128) {
    let start = Instant::now();
    let matcher = black_box(rules)
        .iter()
        .fold(SimpleMatcher::builder(), |builder, (process, id, word)| {
            builder.add_word(*process, *id, word)
        })
        .build()
        .expect("valid benchmark rules");
    (matcher, start.elapsed().as_nanos())
}

fn build_row(suite: &str, case: &str, matcher: &SimpleMatcher, ns: u128, proof: u64) {
    println!("{suite}\t{case}\tbuild\t{ns}\t{proof:016x}");
    println!(
        "{suite}\t{case}\theap_bytes\t{}\t{proof:016x}",
        matcher.heap_bytes()
    );
}

fn validate(matcher: &SimpleMatcher, docs: &[&str]) -> u64 {
    assert!(!docs.is_empty());
    proof::validate(matcher, docs).fingerprint
}

fn serial(suite: &str, case: &str, matcher: &SimpleMatcher, docs: &[&str], proof: u64) {
    let mut measure = |query: &str, run: &mut dyn FnMut() -> usize| {
        bench_docs(suite, case, query, proof, docs.len(), run);
    };
    timing::serial(&mut measure, matcher, docs);
    timing::callbacks(&mut measure, matcher, docs);
}

fn batch(suite: &str, case: &str, matcher: &SimpleMatcher, docs: &[&str], proof: u64) {
    let mut measure = |query: &str, run: &mut dyn FnMut() -> usize| {
        bench_docs(suite, case, query, proof, docs.len(), run);
    };
    timing::batch(&mut measure, matcher, docs);
    #[cfg(feature = "parallel")]
    timing::parallel_batch(&mut measure, matcher, docs);
}

fn matrix_cases() {
    const QUICK: &[&str] = &[
        "tiny-hit",
        "tiny-miss",
        "ascii-long-early",
        "ascii-long-late",
        "ascii-long-miss",
        "normalize-short-hit",
        "normalize-long-ascii-lowercase-miss",
        "normalize-unicode-expanded-late",
        "late-veto",
        "boundary-repeats",
        "shared-prefix-mixed-long-late",
        "cjk-diverse-dense",
        "cjk-disjoint-dense",
        "saturation-dict-dense",
    ];
    for case in matrix::cases() {
        if tier() == Tier::Quick && !QUICK.contains(&case.name) {
            continue;
        }
        let rules: Vec<_> = case
            .rules
            .iter()
            .map(|(bits, id, word)| (ProcessType::from_bits(*bits).unwrap(), *id, word.clone()))
            .collect();
        let (matcher, ns) = build_timed(&rules);
        matrix::verify(
            &case,
            matcher.is_match(&case.text),
            matcher.process(&case.text).len(),
        );
        let docs = [case.text.as_str()];
        validate(&matcher, &docs);
        let proof = outcome::fingerprint(&matcher, &case.text);
        build_row("matrix", case.name, &matcher, ns, proof);
        serial("matrix", case.name, &matcher, &docs, proof);
    }
}

fn corpus_cases() {
    let partitions: &[bool] = if tier() == Tier::Full {
        &[false, true]
    } else {
        &[false]
    };
    for &holdout in partitions {
        let filters = if tier() == Tier::Quick {
            [
                "zh-short-literal-128",
                "en-long-literal-1024",
                "bank-compound",
            ]
            .map(str::to_owned)
            .to_vec()
        } else {
            Vec::new()
        };
        let options = corpus::Options::suite(holdout, tier() == Tier::Full, filters);
        let suite = if holdout {
            "corpus-holdout"
        } else {
            "corpus-dev"
        };
        for case in corpus::cases(&options) {
            let (matcher, ns) = build_timed(&case.rules);
            let docs: Vec<_> = case.documents.lines().collect();
            assert!(!docs.is_empty(), "empty corpus: {}", case.name);
            let stats = proof::validate(&matcher, &docs);
            let record = proof::record(options.partition, case.name, docs.len(), &stats);
            proof::check(&record);
            let proof = stats.fingerprint;
            build_row(suite, case.name, &matcher, ns, proof);
            serial(suite, case.name, &matcher, &docs, proof);
            batch(suite, case.name, &matcher, &docs, proof);
        }
    }
}

fn batch_cases() {
    let fixtures = batch_fixtures::Fixtures::new();
    for (name, matcher, text) in fixtures.cases() {
        if tier() == Tier::Quick && !matches!(name, "short-hit" | "raw-direct-mixed") {
            continue;
        }
        let sizes: &[usize] = match tier() {
            Tier::Quick => &[32],
            Tier::Standard => &[32, 512],
            Tier::Full => &batch_fixtures::SIZES,
        };
        for &size in sizes {
            let docs = fixtures.texts(name, text, size);
            let proof = validate(matcher, &docs);
            batch("batch", &format!("{name}-{size}"), matcher, &docs, proof);
        }
    }
}

fn main() {
    TIER.set(parse()).expect("tier initialized once");
    println!("suite\tcase\tquery\tns\tproof");
    matrix_cases();
    corpus_cases();
    batch_cases();
    shapes::run(tier());
}
