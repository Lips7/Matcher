#[path = "matrix/fixtures.rs"]
#[allow(dead_code)]
mod fixtures;
#[path = "matrix/outcome.rs"]
mod outcome;

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use matcher_rs::{Matcher, ProcessType};

#[derive(Clone, Copy)]
enum Query {
    Exists,
    First,
    All,
}

#[derive(Clone, Copy)]
enum Plan {
    Default,
    Fixed,
}

impl Plan {
    fn parse(value: &str) -> Self {
        match value {
            "default" => Self::Default,
            "fixed" => Self::Fixed,
            _ => panic!("unsupported plan: {value}"),
        }
    }
}

impl Query {
    fn parse(value: &str) -> Self {
        match value {
            "exists" => Self::Exists,
            "first" => Self::First,
            "all-reuse" => Self::All,
            _ => panic!("unsupported query: {value}"),
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 4 {
        panic!("usage: paired <case> <query> <left-plan> <right-plan>");
    }
    let case_name = &args[0];
    let query = Query::parse(&args[1]);
    let case = fixtures::cases()
        .into_iter()
        .find(|case| case.name == case_name)
        .unwrap_or_else(|| panic!("unknown fixture: {case_name}"));

    println!("round\tpair\tblock\tside\tplan\tcase\tquery\telapsed_ns\titerations");
    let mut cell_iterations = None;
    for round in 1..=10 {
        // Reverse construction order between rounds to avoid assigning a fixed
        // allocator/cache warm-up advantage to either plan.
        let left_plan = Plan::parse(&args[2]);
        let right_plan = Plan::parse(&args[3]);
        let (left, right) = if round % 2 == 1 {
            (build(&case, left_plan), build(&case, right_plan))
        } else {
            let right = build(&case, right_plan);
            let left = build(&case, left_plan);
            (left, right)
        };
        verify(&case, &left, &right);
        let mut left_output = Vec::new();
        let mut right_output = Vec::new();
        invoke(&left, &case.text, query, &mut left_output);
        invoke(&right, &case.text, query, &mut right_output);
        let iterations = *cell_iterations.get_or_insert_with(|| {
            shared_iterations(
                &left,
                &right,
                &case.text,
                query,
                &mut left_output,
                &mut right_output,
            )
        });
        for pair in 1..=8 {
            let order = if (round + pair) % 2 == 1 {
                ["left", "right"]
            } else {
                ["right", "left"]
            };
            for (block, plan) in order.into_iter().enumerate() {
                let (matcher, output, label) = if plan == "left" {
                    (&left, &mut left_output, &args[2])
                } else {
                    (&right, &mut right_output, &args[3])
                };
                let elapsed = timed(matcher, &case.text, query, iterations, output);
                println!(
                    "{round}\t{pair}\t{}\t{}\t{}\t{}\t{}:{}:{}\t{}\t{iterations}",
                    block + 1,
                    plan,
                    label,
                    case.name,
                    args[1],
                    args[2],
                    args[3],
                    elapsed.as_nanos()
                );
            }
        }
    }
}

fn build(case: &fixtures::Case, plan: Plan) -> Matcher {
    let builder = if matches!(plan, Plan::Fixed) {
        Matcher::builder().with_fixed_plan()
    } else {
        Matcher::builder()
    };
    case.rules
        .iter()
        .fold(builder, |builder, (bits, id, expression)| {
            builder.rule(
                ProcessType::from_bits(*bits).unwrap(),
                *id,
                expression.as_str(),
            )
        })
        .build()
        .unwrap()
}

fn verify(case: &fixtures::Case, default: &Matcher, fixed: &Matcher) {
    let mut expected = default
        .process(&case.text)
        .into_iter()
        .map(|hit| (hit.process_type.bits(), hit.id, hit.expression.to_owned()))
        .collect::<Vec<_>>();
    expected.sort_unstable();
    fixtures::verify(case, default.is_match(&case.text), expected.len());
    let mut actual = fixed
        .process(&case.text)
        .into_iter()
        .map(|hit| (hit.process_type.bits(), hit.id, hit.expression.to_owned()))
        .collect::<Vec<_>>();
    actual.sort_unstable();
    assert_eq!(actual, expected, "fixed result set differs: {}", case.name);
    fixtures::verify(case, fixed.is_match(&case.text), actual.len());
    let first_identity = |matcher: &Matcher| {
        matcher.find_first_match(&case.text).map(|hit| {
            assert!(case.text.get(hit.range.clone()).is_some(), "{}", case.name);
            (
                hit.rule.process_type.bits(),
                hit.rule.id,
                hit.rule.expression.to_owned(),
                hit.range,
            )
        })
    };
    assert_eq!(
        first_identity(default),
        first_identity(fixed),
        "first result differs: {}",
        case.name
    );
    assert_eq!(
        outcome::fingerprint(default, &case.text),
        outcome::fingerprint(fixed, &case.text),
        "proof fingerprint differs: {}",
        case.name
    );
    for matcher in [default, fixed] {
        let first = matcher.find_first_match(&case.text);
        assert_eq!(first.is_some(), case.expected != 0, "{}", case.name);
        if let Some(first) = first {
            assert!(
                case.text.get(first.range.clone()).is_some(),
                "{}",
                case.name
            );
        }
    }
}

fn shared_iterations<'a, 'b>(
    default: &'a Matcher,
    fixed: &'b Matcher,
    text: &str,
    query: Query,
    default_output: &mut Vec<matcher_rs::RuleMatch<'a>>,
    fixed_output: &mut Vec<matcher_rs::RuleMatch<'b>>,
) -> usize {
    let mut iterations = 1;
    loop {
        let a = timed(default, text, query, iterations, default_output);
        let b = timed(fixed, text, query, iterations, fixed_output);
        if a >= Duration::from_millis(15) || b >= Duration::from_millis(15) {
            return iterations;
        }
        iterations = iterations.checked_mul(2).expect("iteration count overflow");
    }
}

#[inline(never)]
fn timed<'m>(
    matcher: &'m Matcher,
    text: &str,
    query: Query,
    iterations: usize,
    output: &mut Vec<matcher_rs::RuleMatch<'m>>,
) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(invoke(matcher, black_box(text), query, output));
    }
    start.elapsed()
}

fn invoke<'m>(
    matcher: &'m Matcher,
    input: &str,
    query: Query,
    output: &mut Vec<matcher_rs::RuleMatch<'m>>,
) -> usize {
    match query {
        Query::Exists => usize::from(matcher.is_match(input)),
        Query::First => matcher
            .find_first_match(input)
            .map_or(0, |hit| hit.range.end),
        Query::All => {
            output.clear();
            matcher.process_into(input, output);
            output.len()
        }
    }
}
