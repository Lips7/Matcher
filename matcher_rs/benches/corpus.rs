#[path = "corpus/fixtures.rs"]
mod fixtures;
#[path = "corpus/proof.rs"]
mod proof;
#[path = "corpus/timing.rs"]
mod timing;

use std::time::Instant;

use matcher_rs::SimpleMatcher;

fn build(case: &fixtures::Case) -> SimpleMatcher {
    case.rules
        .iter()
        .fold(SimpleMatcher::builder(), |builder, (process, id, word)| {
            builder.add_word(*process, *id, word)
        })
        .build()
        .expect("valid corpus rules")
}

fn main() {
    let options = fixtures::Options::parse();
    let cases = fixtures::cases(&options);
    assert!(!cases.is_empty(), "no corpus cases selected");
    let parallel = if cfg!(feature = "parallel") {
        "enabled"
    } else {
        "disabled"
    };

    if options.verify_only {
        println!("split\tcase\tdocs\tbytes\tmatching_docs\thits\tproof");
    } else {
        println!(
            "case\tsplit\trule_count\tparallel\tquery\tdocs\tbytes\tmatching_docs\thits\tproof\tbuild_ns\theap_bytes\tmedian_ns_per_doc\tmin_ns_per_doc\tmax_ns_per_doc\tsamples"
        );
    }
    // Keep one matcher alive at a time, including during validation and timing.
    for case in cases {
        let start = Instant::now();
        let matcher = build(&case);
        let build_ns = start.elapsed().as_nanos();
        let heap = matcher.heap_bytes();
        let docs: Vec<_> = case.documents.lines().collect();
        assert!(!docs.is_empty(), "empty corpus: {}", case.name);
        let stats = proof::validate(&matcher, &docs);
        let record = proof::record(options.partition, case.name, docs.len(), &stats);
        if !options.allow_custom_data {
            proof::check(&record);
        }
        if options.verify_only {
            println!("{}", record);
            continue;
        }
        let mut measure = |query: &str, run: &mut dyn FnMut() -> usize| {
            let times = timing::measure(docs.len(), run);
            println!(
                "{}\t{}\t{}\t{parallel}\t{query}\t{}\t{}\t{}\t{}\t{:016x}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{}",
                case.name,
                options.partition,
                case.rules.len(),
                docs.len(),
                stats.bytes,
                stats.matching_docs,
                stats.hits,
                stats.fingerprint,
                build_ns,
                heap,
                times.median,
                times.min,
                times.max,
                times.samples,
            );
        };
        timing::serial(&mut measure, &matcher, &docs);
        timing::batch(&mut measure, &matcher, &docs);
        #[cfg(feature = "parallel")]
        timing::parallel_batch(&mut measure, &matcher, &docs);
    }
}
