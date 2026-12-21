//! Ordered batch execution. Parallelism is explicitly requested by the caller.

mod inter;
pub(super) use inter::{exhaustive, exists, find, process};

pub(super) fn map<'a, T>(texts: &[&'a str], output: &mut [T], f: impl Fn(&'a str) -> T) {
    for (slot, &text) in output.iter_mut().zip(texts) {
        *slot = f(text);
    }
}

pub(super) fn check(texts: &[&str]) {
    if super::IN_CALLBACK.get() && texts.iter().any(|text| !text.is_empty()) {
        super::check_reentrant();
    }
}

pub(super) fn run<'a, T: Default>(
    texts: &[&'a str],
    fill: impl FnOnce(&[&'a str], &mut [T]),
) -> Vec<T> {
    check(texts);
    let mut output: Vec<T> = std::iter::repeat_with(T::default)
        .take(texts.len())
        .collect();
    fill(texts, &mut output);
    output
}

#[cfg(feature = "parallel")]
pub(super) fn par_run<'a, T: Default + Send>(
    texts: &[&'a str],
    fill: impl Fn(&[&'a str], &mut [T]) + Sync,
) -> Vec<T> {
    use rayon::prelude::*;

    run(texts, |docs, output| {
        if super::IN_CALLBACK.get() || docs.len() < 16 {
            return fill(docs, output);
        }
        let workers = rayon::current_num_threads();
        if workers <= 1 {
            return fill(docs, output);
        }
        let chunk = docs.len().div_ceil(workers.saturating_mul(4)).max(8);
        output
            .par_chunks_mut(chunk)
            .zip(docs.par_chunks(chunk))
            .for_each(|(out, docs)| fill(docs, out));
    })
}
