//! Profile one suite case and query.

#[path = "../benches/batch/fixtures.rs"]
mod batch;
#[path = "../benches/corpus/callbacks.rs"]
mod callbacks;
#[path = "../benches/corpus/fixtures.rs"]
mod corpus;
#[path = "../benches/matrix/fixtures.rs"]
mod matrix;
#[path = "../benches/corpus/timing.rs"]
mod timing;
#[path = "../benches/suite/transforms.rs"]
mod transforms;

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use matcher_rs::{ProcessType, SimpleMatcher};

struct Case {
    rules: Vec<(ProcessType, u32, String)>,
    documents: Vec<String>,
    expected: Option<usize>,
}

fn load_case(name: &str) -> Option<Case> {
    if let Some(case) = matrix::cases().into_iter().find(|case| case.name == name) {
        return Some(Case {
            rules: case
                .rules
                .into_iter()
                .map(|(bits, id, word)| (ProcessType::from_bits(bits).unwrap(), id, word))
                .collect(),
            documents: vec![case.text],
            expected: Some(case.expected),
        });
    }
    let options = corpus::Options::suite(false, true, vec![name.to_owned()]);
    corpus::cases(&options)
        .into_iter()
        .find(|case| case.name == name)
        .map(|case| Case {
            rules: case.rules,
            documents: case.documents.lines().map(str::to_owned).collect(),
            expected: None,
        })
}

fn build(case: &Case) -> SimpleMatcher {
    case.rules
        .iter()
        .fold(SimpleMatcher::builder(), |builder, (process, id, word)| {
            builder.add_word(*process, *id, word)
        })
        .build()
        .expect("valid fixture rules")
}

#[inline(never)]
fn run_queries(run: &mut dyn FnMut() -> usize, duration: Duration) -> usize {
    black_box(run());
    let start = Instant::now();
    let mut count = 0usize;
    while start.elapsed() < duration {
        for _ in 0..64 {
            count = count.wrapping_add(black_box(run()));
        }
    }
    black_box(count)
}

#[inline(never)]
fn run_builds(case: &Case, duration: Duration) -> usize {
    black_box(build(case));
    let start = Instant::now();
    let mut count = 0usize;
    while start.elapsed() < duration {
        black_box(build(black_box(case)));
        count += 1;
    }
    black_box(count)
}

fn usage() -> ! {
    eprintln!(
        "usage: profile CASE QUERY [SECONDS]\nqueries: is_match, find_match, find_first_match, process, process_into, callback_stop, callback_all, batch_*, par_batch_*, build, text, reduce, emit"
    );
    std::process::exit(2);
}

fn profile_queries(
    matcher: &SimpleMatcher,
    docs: &[&str],
    query: &str,
    duration: Duration,
    batch: bool,
) {
    let mut ran = false;
    let mut measure = |name: &str, run: &mut dyn FnMut() -> usize| {
        if name == query {
            ran = true;
            println!("{name}: {}", run_queries(run, duration));
        }
    };
    if batch {
        timing::batch(&mut measure, matcher, docs);
        #[cfg(feature = "parallel")]
        timing::parallel_batch(&mut measure, matcher, docs);
    } else {
        timing::serial(&mut measure, matcher, docs);
        callbacks::measure(&mut measure, matcher, docs);
    }
    if !ran {
        usage();
    }
}

fn profile_batch_case(name: &str, query: &str, duration: Duration) -> bool {
    let fixtures = batch::Fixtures::new();
    for (case, matcher, text) in fixtures.cases() {
        for size in batch::SIZES {
            if name != format!("{case}-{size}") {
                continue;
            }
            let docs = fixtures.texts(case, text, size);
            profile_queries(matcher, &docs, query, duration, true);
            return true;
        }
    }
    false
}

fn load_transform(name: &str) -> Option<(ProcessType, String)> {
    let inputs = transforms::inputs();
    for (step, process) in transforms::steps() {
        for (density, input) in &inputs {
            if name == format!("{step}-{density}") {
                return Some((process, input.clone()));
            }
        }
    }
    None
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        usage();
    }
    let query = args[1].as_str();
    let seconds = args
        .get(2)
        .map_or(Some(3), |arg| arg.parse::<u64>().ok())
        .filter(|&seconds| seconds > 0)
        .unwrap_or_else(|| usage());
    let duration = Duration::from_secs(seconds);
    if matches!(query, "text" | "reduce" | "emit") {
        let (process, input) = load_transform(&args[0]).unwrap_or_else(|| {
            eprintln!("unknown transform case: {}", args[0]);
            std::process::exit(2);
        });
        let mut run = || transforms::query(process, &input, query);
        println!("{query}: {}", run_queries(&mut run, duration));
        return;
    }
    if (query.starts_with("batch_") || query.starts_with("par_batch_"))
        && profile_batch_case(&args[0], query, duration)
    {
        return;
    }
    let case = load_case(&args[0]).unwrap_or_else(|| {
        eprintln!("unknown case: {}", args[0]);
        std::process::exit(2);
    });
    assert!(!case.documents.is_empty(), "empty fixture documents");
    if query == "build" {
        println!("builds: {}", run_builds(&case, duration));
        return;
    }
    let matcher = build(&case);
    let docs: Vec<_> = case.documents.iter().map(String::as_str).collect();
    let batch = query.starts_with("batch_") || query.starts_with("par_batch_");
    if let Some(expected) = case.expected {
        if batch {
            usage();
        }
        matrix::verify(&args[0], expected, &matcher, docs[0]);
    }
    profile_queries(&matcher, &docs, query, duration, batch);
}
