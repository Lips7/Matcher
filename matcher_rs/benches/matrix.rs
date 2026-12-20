#[path = "matrix/fixtures.rs"]
mod fixtures;
#[path = "matrix/outcome.rs"]
mod outcome;

use std::{hint::black_box, time::Instant};

use matcher_rs::{ProcessType, SimpleMatcher};

fn main() {
    println!("case\tquery\tmedian_ns\tmin_ns\tmax_ns\titerations");
    for case in fixtures::cases().into_iter().filter(fixtures::selected) {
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
        fixtures::verify(
            &case,
            matcher.is_match(&case.text),
            matcher.process(&case.text).len(),
        );
        let proof = outcome::fingerprint(&matcher, &case.text);
        println!(
            "{}\tbuild\t{build_ns}\t{build_ns}\t{build_ns}\t1",
            case.name
        );
        let bytes = matcher.heap_bytes();
        println!("{}\theap-bytes\t{bytes}\t{bytes}\t{bytes}\t1", case.name);
        println!("{}\tproof\t0\t{proof:016x}\t0\t1", case.name);

        fixtures::timing(case.name, "exists", || {
            usize::from(matcher.is_match(black_box(&case.text)))
        });
        fixtures::timing(case.name, "any", || {
            matcher
                .find_match(black_box(&case.text))
                .map_or(0, |hit| hit.word_id as usize + 1)
        });
        let mut output = Vec::new();
        fixtures::timing(case.name, "all-reuse", || {
            output.clear();
            matcher.process_into(black_box(&case.text), &mut output);
            black_box(&output).len()
        });
        fixtures::timing(case.name, "callback-stop", || {
            usize::from(matcher.for_each_match(black_box(&case.text), |hit| {
                black_box(hit);
                true
            }))
        });
        fixtures::timing(case.name, "callback-all", || {
            let mut count = 0;
            matcher.for_each_match(black_box(&case.text), |hit| {
                black_box(hit);
                count += 1;
                false
            });
            black_box(count)
        });
        fixtures::timing(case.name, "first", || {
            matcher
                .find_first_match(black_box(&case.text))
                .map_or(0, |hit| hit.end)
        });
    }
}
