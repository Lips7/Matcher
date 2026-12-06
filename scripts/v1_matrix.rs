// Compiled as a separate executable with the historical crate as a dependency.
#[path = "../matcher_rs/benches/matrix/fixtures.rs"]
mod fixtures;

use std::{hint::black_box, time::Instant};

use matcher_rs::{ProcessType, SimpleMatcherBuilder};

fn main() {
    println!("case\tquery\tmedian_ns\tmin_ns\tmax_ns\titerations");
    for case in fixtures::cases().into_iter().filter(fixtures::selected) {
        if !case.equivalent {
            continue;
        }
        let start = Instant::now();
        let matcher = case
            .rules
            .iter()
            .fold(
                SimpleMatcherBuilder::new(),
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
        println!(
            "{}\tbuild\t{build_ns}\t{build_ns}\t{build_ns}\t1",
            case.name
        );
        fixtures::timing(case.name, "exists", || {
            usize::from(matcher.is_match(black_box(&case.text)))
        });
        let mut output = Vec::new();
        fixtures::timing(case.name, "all-reuse", || {
            output.clear();
            matcher.process_into(black_box(&case.text), &mut output);
            black_box(&output).len()
        });
        let matched = matcher.process(&case.text);
        fixtures::rule_set(
            &case,
            matched.iter().map(|hit| (hit.word_id, hit.word.as_ref())),
        );
    }
}
