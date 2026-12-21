use std::hint::black_box;

use matcher_rs::Matcher;

pub type Measure<'a> = dyn FnMut(&str, &mut dyn FnMut() -> usize) + 'a;

pub fn serial(measure: &mut Measure<'_>, matcher: &Matcher, docs: &[&str]) {
    measure("is_match", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += usize::from(black_box(matcher.is_match(black_box(doc))));
        }
        count
    });
    measure("find_any", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += usize::from(black_box(matcher.find_any(black_box(doc))).is_some());
        }
        count
    });
    measure("find", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += usize::from(black_box(matcher.find(black_box(doc))).is_some());
        }
        count
    });
    measure("match_ids", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            count += black_box(matcher.match_ids(black_box(doc))).len();
        }
        count
    });
    measure("find_all", &mut || {
        docs.iter()
            .map(|doc| black_box(matcher.find_all(black_box(doc))).len())
            .sum()
    });
    let mut output = Vec::new();
    measure("match_ids_into", &mut || {
        let mut count = 0usize;
        for &doc in docs {
            output.clear();
            matcher.match_ids_into(black_box(doc), &mut output);
            count += black_box(&output).len();
        }
        count
    });
}

pub fn batch(measure: &mut Measure<'_>, matcher: &Matcher, docs: &[&str]) {
    measure("batch_is_match", &mut || {
        black_box(matcher.batch_is_match(black_box(docs)))
            .into_iter()
            .filter(|&matched| matched)
            .count()
    });
    measure("batch_match_ids", &mut || {
        black_box(matcher.batch_match_ids(black_box(docs)))
            .into_iter()
            .map(|hits| hits.len())
            .sum()
    });
    measure("batch_find_any", &mut || {
        black_box(matcher.batch_find_any(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
    measure("batch_find", &mut || {
        black_box(matcher.batch_find(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
    measure("batch_find_all", &mut || {
        black_box(matcher.batch_find_all(black_box(docs)))
            .into_iter()
            .map(|hits| hits.len())
            .sum()
    });
}

#[cfg(feature = "parallel")]
pub fn parallel_batch(measure: &mut Measure<'_>, matcher: &Matcher, docs: &[&str]) {
    measure("par_batch_is_match", &mut || {
        black_box(matcher.par_batch_is_match(black_box(docs)))
            .into_iter()
            .filter(|&matched| matched)
            .count()
    });
    measure("par_batch_match_ids", &mut || {
        black_box(matcher.par_batch_match_ids(black_box(docs)))
            .into_iter()
            .map(|hits| hits.len())
            .sum()
    });
    measure("par_batch_find_any", &mut || {
        black_box(matcher.par_batch_find_any(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
    measure("par_batch_find", &mut || {
        black_box(matcher.par_batch_find(black_box(docs)))
            .into_iter()
            .filter(Option::is_some)
            .count()
    });
    measure("par_batch_find_all", &mut || {
        black_box(matcher.par_batch_find_all(black_box(docs)))
            .into_iter()
            .map(|hits| hits.len())
            .sum()
    });
}
