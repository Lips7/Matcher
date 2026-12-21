use std::hint::black_box;

use matcher_rs::SimpleMatcher;

pub type Measure<'a> = dyn FnMut(&str, &mut dyn FnMut() -> usize) + 'a;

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
