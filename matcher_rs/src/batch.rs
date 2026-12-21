//! Ordered batch execution. Parallelism is explicitly requested by the caller.

mod inter;
mod utf8;

pub(super) use inter::{exists, find, process};
pub use utf8::Utf8Batch;

/// Both layouts produce an exact row count and restartable borrowed rows.
pub(crate) trait Rows<'a>: Copy {
    fn rows(self) -> impl ExactSizeIterator<Item = &'a str>;
}

impl<'a> Rows<'a> for &[&'a str] {
    fn rows(self) -> impl ExactSizeIterator<Item = &'a str> {
        self.iter().copied()
    }
}

pub(super) fn map<'a, T>(texts: impl Rows<'a>, output: &mut [T], f: impl Fn(&'a str) -> T) {
    for (slot, text) in output.iter_mut().zip(texts.rows()) {
        *slot = f(text);
    }
}

fn check<'a>(texts: impl Rows<'a>) {
    if super::IN_CALLBACK.get() && texts.rows().any(|text| !text.is_empty()) {
        super::check_reentrant();
    }
}

pub(super) fn run<'a, T: Default, R: Rows<'a>>(texts: R, fill: impl FnOnce(R, &mut [T])) -> Vec<T> {
    check(texts);
    let mut output: Vec<T> = std::iter::repeat_with(T::default)
        .take(texts.rows().len())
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
