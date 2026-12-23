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
        let (matcher, ns, digest) = runner.build_timed(Dictionary {
            kind: RuleKind::Literal,
            rules: &rules,
        });
        let hits = matcher.match_ids(&input);
        match position {
            "early" => assert_eq!(hits.clone(), [0]),
            "late" => assert_eq!(hits.clone(), [(size - 1) as u32]),
            _ => assert!(hits.is_empty()),
        }
        let docs = [input.as_str()];
        let proof = Runner::validate(&matcher, &docs, digest);
        runner.build_row("literal-shape", &case, ns, proof);
        runner.serial("literal-shape", &case, &matcher, &docs, proof);
    }
}
