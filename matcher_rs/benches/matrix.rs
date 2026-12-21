#[path = "matrix/fixtures.rs"]
mod fixtures;
#[path = "matrix/outcome.rs"]
mod outcome;

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use matcher_rs::{ProcessType, SimpleMatcher};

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
        let start = Instant::now();
        let matcher = case
            .rules
            .iter()
            .fold(
                SimpleMatcher::builder(),
                |builder, (bits, id, expression)| {
                    builder.add_word(
                        ProcessType::from_bits(*bits).unwrap(),
                        *id,
                        expression.as_str(),
                    )
                },
            )
            .build()
            .unwrap();
        let build_ns = start.elapsed().as_nanos();
        fixtures::verify(case.name, case.expected, &matcher, &case.text);
        let proof = outcome::fingerprint(&matcher, &case.text);
        println!(
            "{}\tbuild\t{build_ns}\t{build_ns}\t{build_ns}\t1",
            case.name
        );
        let bytes = matcher.heap_bytes();
        println!("{}\theap-bytes\t{bytes}\t{bytes}\t{bytes}\t1", case.name);
        println!("{}\tproof\t0\t{proof:016x}\t0\t1", case.name);

        timing(case.name, "exists", || {
            usize::from(matcher.is_match(black_box(&case.text)))
        });
        timing(case.name, "any", || {
            matcher
                .find_match(black_box(&case.text))
                .map_or(0, |hit| hit.word_id as usize + 1)
        });
        let mut output = Vec::new();
        timing(case.name, "all-reuse", || {
            output.clear();
            matcher.process_into(black_box(&case.text), &mut output);
            black_box(&output).len()
        });
        timing(case.name, "callback-stop", || {
            usize::from(matcher.for_each_match(black_box(&case.text), |hit| {
                black_box(hit);
                true
            }))
        });
        timing(case.name, "callback-all", || {
            let mut count = 0;
            matcher.for_each_match(black_box(&case.text), |hit| {
                black_box(hit);
                count += 1;
                false
            });
            black_box(count)
        });
        timing(case.name, "first", || {
            matcher
                .find_first_match(black_box(&case.text))
                .map_or(0, |hit| hit.end)
        });
    }
}
