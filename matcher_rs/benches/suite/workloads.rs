use std::fmt::Write;

use matcher_rs::Transform;

use super::{Dictionary, RuleKind, Runner, Tier};

pub(super) fn run(runner: &Runner<'_>) {
    for size in [1024_u32, 8192, 32768] {
        for pct in [0, 25, 100] {
            for mode in ["miss", "sparse", "dense"] {
                let case = format!("{size}-t{pct}-{mode}");
                let included = match runner.coverage() {
                    Tier::Quick => case == "1024-t25-sparse",
                    Tier::Standard => matches!(
                        case.as_str(),
                        "1024-t0-miss" | "1024-t25-sparse" | "8192-t25-dense" | "32768-t100-sparse"
                    ),
                    Tier::Full => true,
                };
                if !included || !runner.selected("mixed-rules", &case) {
                    continue;
                }
                let normalized = |id: u32| match pct {
                    0 => false,
                    25 => (id / 4).is_multiple_of(4),
                    _ => true,
                };
                let rules: Vec<_> = (0..size)
                    .map(|id| {
                        let token = format!("key{id:05}z");
                        let expr = match id % 4 {
                            0 => format!("{token}&gate"),
                            1 => format!("{token}~blocked"),
                            2 => format!("{token}{{2,}}"),
                            _ => token,
                        };
                        let transform = if normalized(id) {
                            Transform::NORMALIZE
                        } else {
                            Transform::NONE
                        };
                        (transform, id, expr)
                    })
                    .collect();
                let mut documents = Vec::new();
                let mut expected = Vec::new();
                for row in 0..4 {
                    let gate = row % 2 == 0;
                    let blocked = row % 3 == 0;
                    let repeat = row % 2 == 0;
                    let mut doc = String::from("sample ");
                    let mut ids = Vec::new();
                    for id in 0..size {
                        let present = match mode {
                            "miss" => false,
                            "sparse" => (id + row * 7) % (size / 8) == 0,
                            _ => true,
                        };
                        if !present {
                            continue;
                        }
                        let token = if normalized(id) {
                            format!("KEY{id:05}Z")
                        } else {
                            format!("key{id:05}z")
                        };
                        write!(&mut doc, "{token} ").unwrap();
                        if repeat {
                            write!(&mut doc, "{token} ").unwrap();
                        }
                        let matches = match id % 4 {
                            0 => gate,
                            1 => !blocked,
                            2 => repeat,
                            _ => true,
                        };
                        if matches {
                            ids.push(id);
                        }
                    }
                    if gate {
                        doc.push_str("gate ");
                    }
                    if blocked {
                        doc.push_str("blocked ");
                    }
                    documents.push(doc);
                    expected.push(ids);
                }
                let (matcher, ns, digest) = runner.build_timed(Dictionary {
                    kind: RuleKind::Expression,
                    rules: &rules,
                });
                let docs: Vec<_> = documents.iter().map(String::as_str).collect();
                for (doc, ids) in docs.iter().zip(&expected) {
                    let mut actual = matcher.match_ids(doc);
                    actual.sort_unstable();
                    assert_eq!(&actual, ids, "{case}");
                }
                let proof = Runner::validate(&matcher, &docs, digest);
                runner.build_row("mixed-rules", &case, ns, proof);
                runner.serial("mixed-rules", &case, &matcher, &docs, proof);
                runner.batch("mixed-rules", &case, &matcher, &docs, proof);
            }
        }
    }
}
