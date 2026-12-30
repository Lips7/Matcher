#[path = "suite/runner.rs"]
mod runner;
use runner::Tier;
#[path = "suite/scaling.rs"]
mod scaling;
fn main() {
    let mut args = std::env::args().skip(1);
    let mut focus = runner::Focus::default();
    let mut holdout = false;
    let mut tier = None;
    let mut case = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => (),
            "--focus" => {
                focus.suite = Some(args.next().expect(
                    "expected decisions, matrix, corpus-dev, mixed-rules, batch, evidence, varied or scaling",
                ))
            }
            "--holdout" => holdout = true,
            "--fixed-work" => focus.fixed_work = true,
            "--verify-only" => focus.verify = true,
            "--large" => focus.large = true,
            "--allow-custom-data" => focus.custom = true,
            _ if !arg.starts_with('-') && focus.suite.is_some() => focus.filters.push(arg),
            "--case" => case = Some(args.next().expect("missing [suite/]case")),
            "--tier" => {
                assert!(tier.is_none(), "duplicate --tier");
                tier = Some(match args.next().as_deref() {
                    Some("quick") => Tier::Quick,
                    Some("standard") => Tier::Standard,
                    Some("full") => Tier::Full,
                    _ => panic!("--tier requires quick, standard, or full"),
                });
            }
            "--help" => {
                println!(
                    "suite [--tier quick|standard|full] [--case SUITE/CASE | --focus decisions|matrix|corpus-dev|mixed-rules|batch|evidence|varied|scaling [FILTER ...]] [--holdout --large --verify-only --allow-custom-data --fixed-work]"
                );
                std::process::exit(0);
            }
            _ => panic!("unknown option: {arg}"),
        }
    }
    assert!(
        focus.suite.is_none() || case.is_none(),
        "choose --case or --focus"
    );
    if holdout {
        focus.suite = Some(
            match focus.suite.as_deref() {
                Some("corpus-dev") => "corpus-holdout",
                Some("evidence") => "evidence-holdout",
                Some("varied") => "varied-holdout",
                _ => panic!("--holdout requires --focus corpus-dev, evidence or varied"),
            }
            .into(),
        );
    }
    if focus.fixed_work {
        assert!(
            !focus.verify && focus.suite.as_deref().is_some_and(|s| s != "scaling"),
            "--fixed-work requires --focus on a workload suite without --verify-only"
        );
    }
    if focus.custom || focus.verify || focus.large {
        assert!(
            matches!(
                focus.suite.as_deref(),
                Some("corpus-dev" | "corpus-holdout")
            ),
            "corpus options require --focus corpus-dev"
        );
    }
    if focus.suite.as_deref() == Some("scaling") {
        return scaling::run(tier.unwrap_or_default(), focus.filters);
    }
    assert!(
        matches!(
            focus.suite.as_deref(),
            None | Some(
                "mixed-rules"
                    | "decisions"
                    | "matrix"
                    | "corpus-dev"
                    | "corpus-holdout"
                    | "batch"
                    | "evidence"
                    | "evidence-holdout"
                    | "varied"
                    | "varied-holdout"
            )
        ),
        "unsupported focus"
    );
    runner::run(tier.unwrap_or_default(), case, None, focus);
}
