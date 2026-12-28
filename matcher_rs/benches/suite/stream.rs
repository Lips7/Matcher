//! Compare equal result lifetimes across successive chunks of a verified fixture.
use super::{proof, timing::Measure};
use matcher_rs::Matcher;
use std::hint::black_box;

struct Stream<'a> {
    docs: &'a [&'a str],
    size: usize,
    selector: &'a str,
    mode: &'a str,
}

impl Stream<'_> {
    fn run<T>(
        &self,
        measure: &mut Measure<'_>,
        mut query: impl FnMut(&[&str]) -> Vec<T> + Send,
        count: impl Fn(&T) -> usize + Sync,
    ) {
        measure(self.selector, &mut || {
            black_box(self.docs)
                .chunks(self.size)
                .map(|chunk| {
                    let output = query(chunk);
                    black_box(&output).iter().map(&count).sum::<usize>()
                })
                .sum()
        });
    }

    fn owned<T>(
        &self,
        measure: &mut Measure<'_>,
        single: impl Fn(&str) -> T + Sync,
        batch: impl Fn(&[&str]) -> Vec<T> + Send,
        count: impl Fn(&T) -> usize + Sync,
    ) {
        match self.mode {
            "rows" => self.run(
                measure,
                |chunk| chunk.iter().map(|doc| single(doc)).collect(),
                count,
            ),
            "batch" => self.run(measure, batch, count),
            mode => panic!("unknown mode {mode}"),
        }
    }

    fn reuse<T: Eq + std::fmt::Debug + Send>(
        &self,
        measure: &mut Measure<'_>,
        batch: impl Fn(&[&str], &mut Vec<Vec<T>>) + Sync,
        single: impl Fn(&str) -> Vec<T>,
        key: impl Fn(&T) -> u32,
    ) {
        let mut check = Vec::new();
        for chunk in self.docs.chunks(self.size) {
            batch(chunk, &mut check);
            assert_eq!(check.len(), chunk.len());
            for (doc, row) in chunk.iter().zip(&mut check) {
                let mut expected = single(doc);
                expected.sort_unstable_by_key(&key);
                row.sort_unstable_by_key(&key);
                assert_eq!(row, &expected);
            }
        }
        let mut rows = Vec::new();
        measure(self.selector, &mut || {
            black_box(self.docs)
                .chunks(self.size)
                .map(|chunk| {
                    batch(chunk, &mut rows);
                    black_box(&rows).iter().map(Vec::len).sum::<usize>()
                })
                .sum()
        });
    }
}

pub(super) fn profile(measure: &mut Measure<'_>, m: &Matcher, docs: &[&str], selector: &str) {
    let (api, options) = selector.split_once('@').unwrap();
    let (mode, size) = options.split_once(':').expect("expected MODE:ROWS");
    let size = size.parse::<usize>().expect("expected chunk size");
    assert!(size > 0 && size <= docs.len(), "invalid chunk size");
    let stream = Stream {
        docs,
        size,
        selector,
        mode,
    };
    if mode == "reuse" {
        return match api {
            "batch_match_ids" => stream.reuse(
                measure,
                |c, r| m.batch_match_ids_into(c, r),
                |s| m.match_ids(s),
                |id| *id,
            ),
            "batch_find_all" => stream.reuse(
                measure,
                |c, r| m.batch_find_all_into(c, r),
                |s| m.find_all(s),
                |hit| hit.id,
            ),
            _ => panic!("reuse requires an exhaustive query"),
        };
    }
    // Verify the actual dispatch (including a short final chunk), off the clock.
    for chunk in docs.chunks(size) {
        proof::validate(m, chunk);
    }
    match api {
        "batch_is_match" => stream.owned(
            measure,
            |s| m.is_match(s),
            |c| m.batch_is_match(c),
            |&yes| usize::from(yes),
        ),
        "batch_find_any" => stream.owned(
            measure,
            |s| m.find_any(s),
            |c| m.batch_find_any(c),
            |v| usize::from(v.is_some()),
        ),
        "batch_find" => stream.owned(
            measure,
            |s| m.find(s),
            |c| m.batch_find(c),
            |v| usize::from(v.is_some()),
        ),
        "batch_match_ids" => stream.owned(
            measure,
            |s| m.match_ids(s),
            |c| m.batch_match_ids(c),
            Vec::len,
        ),
        "batch_find_all" => stream.owned(
            measure,
            |s| m.find_all(s),
            |c| m.batch_find_all(c),
            Vec::len,
        ),
        _ => panic!("expected a batch query"),
    }
}
