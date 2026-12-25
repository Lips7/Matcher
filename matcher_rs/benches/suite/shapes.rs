use matcher_rs::Transform;

use super::{Dictionary, RuleKind, Runner, Tier};

pub(super) fn run(runner: &Runner) {
    // Rotate position and dictionary size across scripts and input lengths.
    for i in (0..24).filter(|i| match runner.coverage() {
        Tier::Quick => false,
        Tier::Standard => [0, 5, 10, 15, 16, 21].contains(i),
        Tier::Full => true,
    }) {
        let (script, prefix) = [("ascii", "key"), ("cjk", "詞"), ("emoji", "😀")][i / 8];
        let long = i % 8 >= 4;
        let size = [4, 64, 1024, 16384][i % 4];
        let position = ["early", "late", "miss"][i % 3];
        let case = format!(
            "{script}-{}-{size}-{position}",
            if long { "long" } else { "short" }
        );
        if !runner.selected("literal-shape", &case) {
            continue;
        }
        let word = |id: usize| format!("{prefix}{id:05}");
        let rules: Vec<_> = (0..size)
            .map(|id| (Transform::NONE, id as u32, word(id)))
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
        let expected = match position {
            "early" => Some(0),
            "late" => Some((size - 1) as u32),
            _ => None,
        };
        measure(runner, &case, &rules, &input, expected);
    }

    if matches!(runner.coverage(), Tier::Full) {
        // Distinguish a rare shared prefix from a frequent prefix with
        // few full matches. The same dictionary must handle both.
        for (case, prefix, filler) in [
            ("scattered-32", "", "reading a message "),
            ("shared-32", "customer-", "account updated "),
            ("shared-32-near", "customer-", "customer-other "),
        ] {
            if !runner.selected("literal-shape", case) {
                continue;
            }
            let rules: Vec<_> = (0..32u32)
                .map(|id| {
                    let key = id.wrapping_mul(0x9e37_79b9);
                    (Transform::NONE, id, format!("{prefix}{key:08x}"))
                })
                .collect();
            let input = format!("{}{}", filler.repeat(512), rules[31].2);
            measure(runner, case, &rules, &input, Some(31));
        }
    }
}

fn measure(
    runner: &Runner,
    case: &str,
    rules: &[(Transform, u32, String)],
    input: &str,
    expected: Option<u32>,
) {
    let (matcher, ns, digest) = runner.build_timed(Dictionary {
        kind: RuleKind::Literal,
        rules,
    });
    assert_eq!(matcher.match_ids(input), expected.as_slice());
    let docs = [input];
    let proof = Runner::validate(&matcher, &docs, digest);
    runner.build_row("literal-shape", case, ns, proof);
    runner.serial("literal-shape", case, &matcher, &docs, proof);
}
