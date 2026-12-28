//! Profile the same list of documents in consecutive chunks. Both implementations
//! materialize one result per row, consume the same representation and drop it.
use super::{proof, timing::Measure};
use matcher_rs::Matcher;
use std::hint::black_box;

pub(super) fn profile(measure: &mut Measure<'_>, matcher: &Matcher, docs: &[&str], selector: &str) {
    let (api, options) = selector.split_once('@').unwrap();
    let (mode, size) = options.split_once(':').expect("expected MODE:ROWS");
    let size = size.parse::<usize>().expect("expected chunk size");
    assert!(size > 0 && size <= docs.len(), "invalid chunk size");
    // Verify the actual dispatch (including a short final chunk), off the clock.
    for chunk in docs.chunks(size) {
        proof::validate(matcher, chunk);
    }

    macro_rules! compare {
        ($single:ident, $batch:ident, $count:expr) => {{
            let consume = $count;
            match mode {
                "rows" => measure(selector, &mut || {
                    black_box(docs)
                        .chunks(size)
                        .map(|chunk| {
                            let out: Vec<_> =
                                chunk.iter().map(|doc| matcher.$single(doc)).collect();
                            black_box(&out).iter().map(consume).sum::<usize>()
                        })
                        .sum()
                }),
                "batch" => measure(selector, &mut || {
                    black_box(docs)
                        .chunks(size)
                        .map(|chunk| {
                            let out = matcher.$batch(chunk);
                            black_box(&out).iter().map(consume).sum::<usize>()
                        })
                        .sum()
                }),
                _ => panic!("unknown mode {mode}"),
            }
        }};
    }
    match api {
        "batch_is_match" => compare!(is_match, batch_is_match, |&yes: &bool| usize::from(yes)),
        "batch_find_any" => compare!(find_any, batch_find_any, |v: &Option<_>| usize::from(
            v.is_some()
        )),
        "batch_find" => compare!(find, batch_find, |v: &Option<_>| usize::from(v.is_some())),
        "batch_match_ids" => compare!(match_ids, batch_match_ids, Vec::len),
        "batch_find_all" => compare!(find_all, batch_find_all, Vec::len),
        _ => panic!("expected a batch query"),
    }
}
