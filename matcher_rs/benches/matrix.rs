#[path = "common/build.rs"]
mod build;
#[path = "matrix/fixtures.rs"]
mod fixtures;
#[path = "corpus/proof.rs"]
mod proof;

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use matcher_rs::{Matcher, Transform};

fn selected(case: &fixtures::Case) -> bool {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    args.is_empty() || args.iter().any(|filter| case.name.contains(filter))
}

fn timing(name: &str, query: &str, mut run: impl FnMut() -> usize) {
    let mut iterations = 1;
    loop {
        let elapsed = run_sample(iterations, &mut run);
        if elapsed >= Duration::from_millis(12) {
            break;
        }
        iterations *= 2;
    }

    let mut per_call = [0.0; 5];
    for sample in &mut per_call {
        *sample = run_sample(iterations, &mut run).as_secs_f64() * 1e9 / iterations as f64;
    }
    per_call.sort_unstable_by(f64::total_cmp);
    println!(
        "{name}\t{query}\t{:.2}\t{:.2}\t{:.2}\t{iterations}",
        per_call[2], per_call[0], per_call[4]
    );
}

fn run_sample(iterations: usize, run: &mut impl FnMut() -> usize) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(run());
    }
    start.elapsed()
}

fn main() {
    println!("case\tquery\tmedian_ns\tmin_ns\tmax_ns\titerations");
    for case in fixtures::cases().into_iter().filter(selected) {
        let (matcher, samples) = build::measure(|| {
            case.rules
                .iter()
                .fold(Matcher::builder(), |builder, (bits, id, expression)| {
                    builder.add_rule(
                        *id,
                        Transform::from_bits(*bits).unwrap(),
                        expression.as_str(),
                    )
                })
                .build()
                .unwrap()
        });
        fixtures::verify(case.name, case.expected, &matcher, &case.text);
        let proof = proof::validate(&matcher, &[case.text.as_str()]).fingerprint;
        println!(
            "{}\tbuild\t{}\t{}\t{}\t{}",
            case.name,
            samples[2],
            samples[0],
            samples[4],
            samples.len()
        );
        let bytes = matcher.heap_bytes();
        println!("{}\theap-bytes\t{bytes}\t{bytes}\t{bytes}\t1", case.name);
        println!("{}\tproof\t0\t{proof:016x}\t0\t1", case.name);

        timing(case.name, "exists", || {
            usize::from(matcher.is_match(black_box(&case.text)))
        });
        timing(case.name, "any", || {
            matcher
                .find_any(black_box(&case.text))
                .map_or(0, |id| id as usize + 1)
        });
        let mut output = Vec::new();
        timing(case.name, "all-reuse", || {
            output.clear();
            matcher.match_ids_into(black_box(&case.text), &mut output);
            black_box(&output).len()
        });
        let mut hits = Vec::new();
        timing(case.name, "find-all-reuse", || {
            hits.clear();
            matcher.find_all_into(black_box(&case.text), &mut hits);
            black_box(&hits).len()
        });
        timing(case.name, "find-all", || {
            black_box(matcher.find_all(black_box(&case.text))).len()
        });
        timing(case.name, "first", || {
            matcher.find(black_box(&case.text)).map_or(0, |hit| hit.end)
        });
    }
}
