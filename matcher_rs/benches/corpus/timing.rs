use std::{hint::black_box, time::Instant};

use matcher_rs::SimpleMatcher;

type Measure<'a> = dyn FnMut(&str, &mut dyn FnMut() -> usize) + 'a;

pub struct Times {
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub samples: usize,
}

fn sample(cycles: usize, run: &mut dyn FnMut() -> usize) -> u128 {
    let start = Instant::now();
    for _ in 0..cycles {
        black_box(run());
    }
    start.elapsed().as_nanos()
}

pub fn measure(docs: usize, run: &mut dyn FnMut() -> usize) -> Times {
    let mut cycles = 1;
    while sample(cycles, run) < 20_000_000 {
        cycles *= 2;
    }
    let mut samples = [0.0; 5];
    for value in &mut samples {
        *value = sample(cycles, run) as f64 / (cycles as f64 * docs as f64);
    }
    samples.sort_unstable_by(f64::total_cmp);
    Times {
        median: samples[2],
        min: samples[0],
        max: samples[4],
        samples: samples.len(),
    }
}

pub fn serial(measure: &mut Measure<'_>, matcher: &SimpleMatcher, docs: &[&str]) {
    measure("is_match", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += usize::from(black_box(matcher.is_match(black_box(doc))));
        }
        count
    });
    measure("find_match", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += usize::from(black_box(matcher.find_match(black_box(doc))).is_some());
        }
        count
    });
    measure("find_first_match", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += usize::from(black_box(matcher.find_first_match(black_box(doc))).is_some());
        }
        count
    });
    measure("process", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += black_box(matcher.process(black_box(doc))).len();
        }
        count
    });
    let mut output = Vec::new();
    measure("process_into", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            output.clear();
            matcher.process_into(black_box(doc), &mut output);
            count += black_box(&output).len();
        }
        count
    });
}

pub fn batch(measure: &mut Measure<'_>, matcher: &SimpleMatcher, docs: &[&str]) {
    measure("batch_is_match", &mut || {
        black_box(matcher.batch_is_match(black_box(docs)))
            .into_iter()
            .filter(|&matched| matched)
            .count()
    });
    measure("batch_process", &mut || {
        black_box(matcher.batch_process(black_box(docs)))
            .into_iter()
            .map(|hits| hits.len())
            .sum()
    });
    measure("batch_find_match", &mut || {
        black_box(matcher.batch_find_match(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
    measure("batch_find_first_match", &mut || {
        black_box(matcher.batch_find_first_match(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
}

#[cfg(feature = "parallel")]
pub fn parallel_batch(measure: &mut Measure<'_>, matcher: &SimpleMatcher, docs: &[&str]) {
    measure("par_batch_is_match", &mut || {
        black_box(matcher.par_batch_is_match(black_box(docs)))
            .into_iter()
            .filter(|&matched| matched)
            .count()
    });
    measure("par_batch_process", &mut || {
        black_box(matcher.par_batch_process(black_box(docs)))
            .into_iter()
            .map(|hits| hits.len())
            .sum()
    });
    measure("par_batch_find_match", &mut || {
        black_box(matcher.par_batch_find_match(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
    measure("par_batch_find_first_match", &mut || {
        black_box(matcher.par_batch_find_first_match(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
}

// The standalone corpus benchmark does not measure callbacks.
#[allow(dead_code)]
pub fn callbacks(measure: &mut Measure<'_>, matcher: &SimpleMatcher, docs: &[&str]) {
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
