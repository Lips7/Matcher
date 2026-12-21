use std::hash::{DefaultHasher, Hash, Hasher};

use matcher_rs::{ProcessType, reduce_text_process, reduce_text_process_emit, text_process};

use super::{Tier, bench, build_row, build_timed, serial, transforms as transform_cases, validate};

fn transform_proof(process: ProcessType, input: &str, query: &str) -> u64 {
    let mut proof = DefaultHasher::new();
    match query {
        "text" => text_process(process, input).hash(&mut proof),
        "reduce" => reduce_text_process(process, input).hash(&mut proof),
        "emit" => reduce_text_process_emit(process, input).hash(&mut proof),
        _ => unreachable!(),
    }
    proof.finish()
}

fn transforms(tier: Tier) {
    let steps = transform_cases::steps();
    let inputs = transform_cases::inputs();
    if tier == Tier::Full {
        // Check each nonempty combination independently without timing all
        // masks.
        for bits in 1..64 {
            let process = ProcessType::from_bits(bits << 1).expect("valid transform bits");
            for (_, input) in &inputs {
                let final_text = text_process(process, input);
                let all = reduce_text_process(process, input);
                let emitted = reduce_text_process_emit(process, input);
                assert_eq!(all.last().map(|s| s.as_ref()), Some(final_text.as_ref()));
                assert_eq!(
                    emitted.last().map(|s| s.as_ref()),
                    Some(final_text.as_ref())
                );
            }
        }
    }

    let count = match tier {
        Tier::Quick => 6,
        Tier::Standard => 9,
        Tier::Full => steps.len(),
    };
    for (step, process) in steps.into_iter().take(count) {
        for (density, input) in inputs.iter().take(if tier == Tier::Quick { 1 } else { 3 }) {
            let case = format!("{step}-{density}");
            for query in ["text", "reduce", "emit"] {
                let proof = transform_proof(process, input, query);
                bench("transform", &case, query, proof, || {
                    transform_cases::query(process, input, query)
                });
            }
        }
    }
}

fn literals(tier: Tier) {
    // Rotate position and dictionary size across scripts and input lengths.
    for i in (0..24).filter(|i| match tier {
        Tier::Quick => false,
        Tier::Standard => [0, 5, 10, 15, 16, 21].contains(i),
        Tier::Full => true,
    }) {
        let (script, prefix) = [("ascii", "key"), ("cjk", "詞"), ("emoji", "😀")][i / 8];
        let long = i % 8 >= 4;
        let size = [4, 64, 1024, 16384][i % 4];
        let position = ["early", "late", "miss"][i % 3];
        let word = |id: usize| format!("{prefix}{id:05}");
        let rules: Vec<_> = (0..size)
            .map(|id| (ProcessType::None, id as u32, word(id)))
            .collect();
        let (unit, repeats) = match script {
            "ascii" => ("x ", if long { 2048 } else { 2 }),
            "cjk" => ("字 ", if long { 1024 } else { 2 }),
            _ => ("🙂 ", if long { 820 } else { 2 }),
        };
        let filler = unit.repeat(repeats);
        let target = match position {
            "early" => word(0),
            "late" => word(size - 1),
            _ => word(99999),
        };
        let input = if position == "early" {
            format!("{target} {filler}")
        } else {
            format!("{filler} {target}")
        };
        let (matcher, ns) = build_timed(&rules);
        let hits = matcher.process(&input);
        match position {
            "early" => assert_eq!(hits.iter().map(|hit| hit.word_id).collect::<Vec<_>>(), [0]),
            "late" => assert_eq!(
                hits.iter().map(|hit| hit.word_id).collect::<Vec<_>>(),
                [(size - 1) as u32]
            ),
            _ => assert!(hits.is_empty()),
        }
        let case = format!(
            "{script}-{}-{size}-{position}",
            if long { "long" } else { "short" }
        );
        let docs = [input.as_str()];
        let proof = validate(&matcher, &docs);
        build_row("literal-shape", &case, &matcher, ns, proof);
        serial("literal-shape", &case, &matcher, &docs, proof);
    }
}

pub(super) fn run(tier: Tier) {
    transforms(tier);
    literals(tier);
}
