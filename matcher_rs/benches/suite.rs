#[path = "suite/runner.rs"]
mod runner;
use runner::Tier;
fn main() {
    let mut args = std::env::args().skip(1);
    let mut tier = None;
    let mut case = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => (),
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
                println!("suite [--tier quick|standard|full] [--case SUITE/CASE]");
                std::process::exit(0);
            }
            _ => panic!("unknown option: {arg}"),
        }
    }
    runner::run(tier.unwrap_or(Tier::Standard), case, None);
}
