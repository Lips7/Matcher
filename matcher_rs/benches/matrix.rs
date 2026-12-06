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
        let builder =
            if std::env::var_os("MATCHER_SEARCH_PLAN").is_some_and(|name| name != "default") {
                builder.with_fixed_plan()
            } else {
                builder
            };
        #[cfg(feature = "_bench")]
        let builder = if std::env::var_os("MATCHER_DIRECT_EVIDENCE").is_some() {
            builder.with_direct_evidence()
        } else {
            builder
        };
        #[cfg(feature = "_bench")]
        let builder = match std::env::var("MATCHER_SEARCH_PLAN").as_deref() {
            Ok(name) => {
                use matcher_rs::SearchBackend::*;
                match name {
                    "default" => Matcher::builder(),
                    "fixed" => builder.with_fixed_plan(),
                    "auto" => builder,
                    "nfa" => builder.with_search_backend(Nfa),
                    "dfa" => builder.with_search_backend(Dfa),
                    "byte-daac" => builder.with_search_backend(ByteDaac),
                    "char-daac" => builder.with_search_backend(CharDaac),
                    "shared" => builder.with_shared_index(),
                    "interned" => builder.with_interned_indexes(),
                    "literal-proof" => builder.with_literal_proofs(),
                    "adaptive-proof" => builder.with_adaptive_literal_proofs(),
                    "sparse-state" => builder.with_sparse_state(),
                    "adaptive-state" => builder.with_adaptive_state(),
                    "combined" => builder.with_adaptive_literal_proofs().with_adaptive_state(),
                    "literal-plan" => builder.with_compiled_literal_queries(),
                    "combined-literal" => builder
                        .with_adaptive_literal_proofs()
                        .with_adaptive_state()
                        .with_compiled_literal_queries(),
                    "position-prefix" => builder
                        .with_adaptive_literal_proofs()
                        .with_adaptive_state()
                        .with_position_prefix(),
                    "position-single" => builder
                        .with_adaptive_literal_proofs()
                        .with_adaptive_state()
                        .with_position_single(),
                    "position-resume" => builder
                        .with_adaptive_literal_proofs()
                        .with_adaptive_state()
                        .with_position_resume(),
                    unknown => panic!("unknown search plan: {unknown}"),
                }
            }
            Err(_) => builder,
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
        #[cfg(feature = "_bench")]
        {
            let bytes = matcher.index_heap_bytes();
            println!("{}\tindex-heap\t{bytes}\t{bytes}\t{bytes}\t1", case.name);
        }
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
        let matched = matcher.process(&case.text);
        fixtures::rule_set(&case, matched.iter().map(|hit| (hit.id, hit.expression)));
        #[cfg(feature = "_bench")]
        {
            let proof = outcome(&matcher, &case.text);
            println!("{}\tproof\t0\t{proof:016x}\t0\t1", case.name);
        }
    }
}

#[cfg(feature = "_bench")]
fn outcome(matcher: &Matcher, text: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};

    let mut hits = matcher.process(text);
    hits.sort_unstable_by_key(|hit| (hit.process_type.bits(), hit.id));
    let first = matcher.find_first_match(text);
    assert_eq!(matcher.is_match(text), !hits.is_empty());
    assert_eq!(first.is_some(), !hits.is_empty());
    if let Some(hit) = matcher.find_match(text) {
        assert!(hits.contains(&hit));
    } else {
        assert!(hits.is_empty());
    }
    let mut out = DefaultHasher::new();
    for hit in &hits {
        (hit.process_type.bits(), hit.id, hit.expression).hash(&mut out);
    }
    if let Some(hit) = first {
        assert!(hits.contains(&hit.rule));
        assert!(text.get(hit.range.clone()).is_some());
        (hit.rule.process_type.bits(), hit.rule.id, hit.range).hash(&mut out);
    }
    out.finish()
}
