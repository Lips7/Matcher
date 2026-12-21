use std::hint::black_box;

use matcher_rs::SimpleMatcher;

use super::timing::Measure;

pub fn measure(measure: &mut Measure<'_>, matcher: &SimpleMatcher, docs: &[&str]) {
    measure("callback_stop", &mut || {
        docs.iter()
            .map(|doc| {
                usize::from(matcher.for_each_match(black_box(doc), |hit| {
                    black_box(hit);
                    true
                }))
            })
            .sum()
    });
    measure("callback_all", &mut || {
        let mut count = 0;
        for doc in docs {
            matcher.for_each_match(black_box(doc), |hit| {
                black_box(hit);
                count += 1;
                false
            });
        }
        count
    });
}
