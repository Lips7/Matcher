//! Compare individual queries with serial batches at several batch sizes.
use crate::runner::{Tier, corpus, dictionary, measure, proof};
use matcher_rs::Matcher;
use std::hint::black_box;

fn ns_per_doc<T>(tier: Tier, run: impl Fn() -> T, docs: usize) -> f64 {
    let mut samples = measure(tier, None, docs, &mut || {
        black_box(run());
        0
    });
    samples.sort_unstable_by(f64::total_cmp);
    samples[2]
}

fn compare<'a, T>(
    case: &str,
    docs: &[&'a str],
    query: &str,
    tier: Tier,
    single: impl Fn(&'a str) -> T,
    batch: impl Fn() -> Vec<T>,
) {
    let single_ns = ns_per_doc(
        tier,
        || {
            for &doc in docs {
                black_box(single(black_box(doc)));
            }
        },
        docs.len(),
    );
    let collect_ns = ns_per_doc(
        tier,
        || {
            black_box(docs)
                .iter()
                .copied()
                .map(&single)
                .collect::<Vec<_>>()
        },
        docs.len(),
    );
    let batch_ns = ns_per_doc(tier, batch, docs.len());
    println!(
        "{case}\t{}\t{query}\t{single_ns:.2}\t{collect_ns:.2}\t{batch_ns:.2}\t{:.3}\t{:.3}",
        docs.len(),
        single_ns / batch_ns,
        collect_ns / batch_ns
    );
}

fn queries(case: &str, matcher: &Matcher, docs: &[&str], tier: Tier) {
    compare(
        case,
        docs,
        "is_match",
        tier,
        |doc| matcher.is_match(doc),
        || matcher.batch_is_match(black_box(docs)),
    );
    compare(
        case,
        docs,
        "match_ids",
        tier,
        |doc| matcher.match_ids(doc),
        || matcher.batch_match_ids(black_box(docs)),
    );
    compare(
        case,
        docs,
        "find_any",
        tier,
        |doc| matcher.find_any(doc),
        || matcher.batch_find_any(black_box(docs)),
    );
    compare(
        case,
        docs,
        "find",
        tier,
        |doc| matcher.find(doc),
        || matcher.batch_find(black_box(docs)),
    );
    compare(
        case,
        docs,
        "find_all",
        tier,
        |doc| matcher.find_all(doc),
        || matcher.batch_find_all(black_box(docs)),
    );
}

pub fn run(tier: Tier, filters: Vec<String>) {
    let filters = if filters.is_empty() {
        [
            "en-long-literal-1024",
            "zh-short-literal-4096",
            "mixed-short-literal-2048",
            "mixed-medium-literal-2048",
            "mixed-long-literal-2048",
            "bank-compound",
        ]
        .map(str::to_owned)
        .to_vec()
    } else {
        filters
    };
    let options = corpus::Options::suite(false, false, filters);
    println!(
        "case\tdocs\tquery\tsingle_ns_per_doc\tcollect_ns_per_doc\tbatch_ns_per_doc\tspeedup_vs_single\tspeedup_vs_collect"
    );
    let cases = corpus::cases(&options);
    assert!(!cases.is_empty(), "no scaling cases selected");
    for case in cases {
        let dict = dictionary::Dictionary {
            kind: case.kind,
            rules: &case.rules,
        };
        let matcher = dict.build();
        dict.verify(&matcher);
        let source: Vec<_> = case.documents.lines().collect();
        assert!(!source.is_empty());
        for size in [32, 512, 2048] {
            let docs: Vec<_> = source.iter().copied().cycle().take(size).collect();
            proof::validate(&matcher, &docs);
            queries(case.name, &matcher, &docs, tier);
        }
    }
}
