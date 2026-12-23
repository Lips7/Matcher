use super::batch_scan;
use crate::{Match, Matcher, RuleId};

fn map<'a, T>(texts: &[&'a str], output: &mut [T], mut f: impl FnMut(&'a str) -> T) {
    for (slot, &text) in output.iter_mut().zip(texts) {
        *slot = f(text);
    }
}

fn run<'a, T: Default>(texts: &[&'a str], fill: impl FnOnce(&[&'a str], &mut [T])) -> Vec<T> {
    let mut output: Vec<T> = std::iter::repeat_with(T::default)
        .take(texts.len())
        .collect();
    fill(texts, &mut output);
    output
}

#[cfg(feature = "parallel")]
fn par_run<'a, T: Default + Send>(
    texts: &[&'a str],
    fill: impl Fn(&[&'a str], &mut [T]) + Sync,
) -> Vec<T> {
    use rayon::prelude::*;

    run(texts, |docs, output| {
        observe!(ParallelCalls);
        if docs.len() < 16 {
            observe!(SerialFallbacks);
            return fill(docs, output);
        }
        let workers = rayon::current_num_threads();
        if workers <= 1 {
            observe!(SerialFallbacks);
            return fill(docs, output);
        }
        let chunk = docs.len().div_ceil(workers.saturating_mul(4)).max(8);
        output
            .par_chunks_mut(chunk)
            .zip(docs.par_chunks(chunk))
            .for_each(|(out, docs)| {
                observe!(WorkerChunks);
                fill(docs, out)
            });
    })
}

fn reset_rows<T>(results: &mut Vec<T>, offsets: &mut Vec<usize>, rows: usize) {
    results.clear();
    offsets.clear();
    offsets.reserve(rows + 1);
    offsets.push(0);
}

impl Matcher {
    #[cfg(feature = "parallel")]
    fn par_witness<'a, T: Default + Send>(
        &self,
        texts: &[&'a str],
        fill: impl Fn(&[&'a str], &mut [T]) + Sync,
    ) -> Vec<T> {
        // Short raw witness queries often finish before a second worker
        // can take a chunk. Bound the length prepass as well as the bytes.
        if (16..=64).contains(&texts.len())
            && self.compiled.raw_witness()
            && texts.iter().map(|s| s.len() as u64).sum::<u64>() <= 8192
        {
            observe!(ParallelCalls);
            observe!(SerialFallbacks);
            return run(texts, fill);
        }
        par_run(texts, fill)
    }

    // General queries share one scratch borrow per serial batch or Rayon chunk.
    fn batch_witness<T>(
        &self,
        texts: &[&str],
        output: &mut [T],
        literal: impl Fn(&str) -> T,
        project: impl Fn(Option<RuleId>) -> T,
    ) {
        if self.compiled.literal_queries() {
            return map(texts, output, literal);
        }
        crate::matcher::SCRATCH.with_borrow_mut(|scratch| {
            map(texts, output, |text| {
                if text.is_empty() {
                    return project(None);
                }
                observe!(GeneralQueries);
                project(self.compiled.any(text, scratch))
            });
        });
    }

    fn batch_is_match_into(&self, texts: &[&str], output: &mut [bool]) {
        if !batch_scan::exists(texts, &self.compiled, output) {
            self.batch_witness(texts, output, |text| self.is_match(text), |id| id.is_some());
        }
    }

    fn batch_find_any_into(&self, texts: &[&str], output: &mut [Option<RuleId>]) {
        if !batch_scan::find_any(texts, &self.compiled, output) {
            self.batch_witness(texts, output, |text| self.find_any(text), |id| id);
        }
    }

    fn fill_batch_results(&self, texts: &[&str], output: &mut [Vec<RuleId>]) {
        if !batch_scan::collect(
            texts,
            &self.compiled,
            output,
            |text| self.match_ids(text),
            |id, _, _| id,
        ) {
            map(texts, output, |text| self.match_ids(text));
        }
    }

    /// Returns one existence result per input, in input order.
    pub fn batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        run(texts, |docs, out| self.batch_is_match_into(docs, out))
    }

    /// Returns the satisfied IDs for each input, in input order. ID order within each row is
    /// unspecified.
    pub fn batch_match_ids(&self, texts: &[&str]) -> Vec<Vec<RuleId>> {
        run(texts, |docs, out| self.fill_batch_results(docs, out))
    }

    /// Replaces both vectors with flat IDs and row offsets. Row `i` is
    /// `results[offsets[i]..offsets[i + 1]]`. Offsets have length `texts.len() + 1`, starting
    /// at zero. ID order within a row is unspecified.
    pub fn batch_match_ids_into(
        &self,
        texts: &[&str],
        results: &mut Vec<RuleId>,
        offsets: &mut Vec<usize>,
    ) {
        self.flat(
            texts,
            results,
            offsets,
            |docs, out| self.fill_batch_results(docs, out),
            |text, out| self.append_match_ids(text, out),
        )
    }

    fn flat<T>(
        &self,
        texts: &[&str],
        results: &mut Vec<T>,
        offsets: &mut Vec<usize>,
        fill: impl Fn(&[&str], &mut [Vec<T>]),
        append: impl Fn(&str, &mut Vec<T>),
    ) {
        reset_rows(results, offsets, texts.len());
        if batch_scan::exhaustive(texts, &self.compiled).is_some() {
            // DFA lanes finish out of order. Drain bounded windows in row
            // order.
            let mut slots: [Vec<_>; 64] = std::array::from_fn(|_| Vec::new());
            for chunk in texts.chunks(slots.len()) {
                let rows = &mut slots[..chunk.len()];
                fill(chunk, rows);
                for row in rows {
                    results.append(row);
                    offsets.push(results.len());
                }
            }
        } else {
            for text in texts {
                append(text, results);
                offsets.push(results.len());
            }
        }
    }

    /// Returns any satisfied ID for each input, in input order. A missing match is `None`.
    pub fn batch_find_any(&self, texts: &[&str]) -> Vec<Option<RuleId>> {
        run(texts, |docs, out| self.batch_find_any_into(docs, out))
    }

    /// Returns the earliest proof for each input, in input order. Each proof uses original
    /// UTF-8 byte offsets.
    pub fn batch_find(&self, texts: &[&str]) -> Vec<Option<Match>> {
        texts.iter().map(|text| self.find(text)).collect()
    }

    #[cfg(feature = "parallel")]
    /// Returns one existence result per input, in input order. Uses the current Rayon pool when
    /// parallel execution is worthwhile. Requires the `parallel` feature.
    pub fn par_batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        self.par_witness(texts, |docs, out| self.batch_is_match_into(docs, out))
    }

    #[cfg(feature = "parallel")]
    /// Returns the satisfied IDs for each input, in input order. ID order within each row is
    /// unspecified. Uses the current Rayon pool when parallel execution is worthwhile. Requires
    /// the `parallel` feature.
    pub fn par_batch_match_ids(&self, texts: &[&str]) -> Vec<Vec<RuleId>> {
        par_run(texts, |docs, out| self.fill_batch_results(docs, out))
    }

    #[cfg(feature = "parallel")]
    /// Returns any satisfied ID for each input, in input order. A missing match is `None`. Uses
    /// the current Rayon pool when parallel execution is worthwhile. Requires the `parallel`
    /// feature.
    pub fn par_batch_find_any(&self, texts: &[&str]) -> Vec<Option<RuleId>> {
        self.par_witness(texts, |docs, out| self.batch_find_any_into(docs, out))
    }

    #[cfg(feature = "parallel")]
    /// Returns the earliest proof for each input, in input order. Each proof uses original
    /// UTF-8 byte offsets. Uses the current Rayon pool when parallel execution is worthwhile.
    /// Requires the `parallel` feature.
    pub fn par_batch_find(&self, texts: &[&str]) -> Vec<Option<Match>> {
        par_run(texts, |docs, out| map(docs, out, |text| self.find(text)))
    }

    /// Returns one earliest proof per satisfied rule for each input, in input order. Proof
    /// order within a row is unspecified.
    pub fn batch_find_all(&self, texts: &[&str]) -> Vec<Vec<Match>> {
        run(texts, |docs, out| self.fill_positions(docs, out))
    }

    /// Replaces both vectors with flat proofs and row offsets. Row `i` is
    /// `results[offsets[i]..offsets[i + 1]]`. Offsets have length `texts.len() + 1`, starting
    /// at zero. Proof order within a row is unspecified.
    pub fn batch_find_all_into(
        &self,
        texts: &[&str],
        results: &mut Vec<Match>,
        offsets: &mut Vec<usize>,
    ) {
        self.flat(
            texts,
            results,
            offsets,
            |docs, out| self.fill_positions(docs, out),
            |text, out| self.append_find_all(text, out),
        )
    }

    fn fill_positions(&self, texts: &[&str], output: &mut [Vec<Match>]) {
        if !batch_scan::collect(
            texts,
            &self.compiled,
            output,
            |text| self.find_all(text),
            |id, start, end| Match { id, start, end },
        ) {
            map(texts, output, |text| self.find_all(text));
        }
    }

    #[cfg(feature = "parallel")]
    /// Returns one earliest proof per satisfied rule for each input, in input order. Proof
    /// order within a row is unspecified. Uses the current Rayon pool when parallel execution
    /// is worthwhile. Requires the `parallel` feature.
    pub fn par_batch_find_all(&self, texts: &[&str]) -> Vec<Vec<Match>> {
        par_run(texts, |docs, out| self.fill_positions(docs, out))
    }
}
