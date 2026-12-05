#[path = "matrix/fixtures.rs"]
mod fixtures;

use std::{hint::black_box, time::Instant};

use matcher_rs::{Matcher, ProcessType};

fn main() {
    println!("case\tquery\tmedian_ns\tmin_ns\tmax_ns\titerations");
    for case in fixtures::cases().into_iter().filter(fixtures::selected) {
        let _v1_equivalent = case.equivalent;
        let builder = Matcher::builder();
        #[cfg(feature = "_bench")]
        let builder = if std::env::var_os("MATCHER_DIRECT_EVIDENCE").is_some() {
            builder.with_direct_evidence()
        } else {
            builder
        };
        let start = Instant::now();
        let matcher = case
            .rules
            .iter()
            .fold(builder, |builder, (bits, id, expression)| {
                builder.rule(
                    ProcessType::from_bits(*bits).unwrap(),
                    *id,
                    expression.as_str(),
                )
            })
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
        fixtures::timing(case.name, "first", || {
            matcher
                .find_first_match(black_box(&case.text))
                .map_or(0, |hit| hit.range.end)
        });
    }
}
