use crate::{
    RuleId,
    compiler::Compiled,
    query::{Bitmap, Seen},
    search::{BatchDfa, MIN_BLOCK_BYTES},
};

pub(crate) fn map<'a, T>(texts: &[&'a str], output: &mut [T], mut f: impl FnMut(&'a str) -> T) {
    for (slot, &text) in output.iter_mut().zip(texts) {
        *slot = f(text);
    }
}

impl Compiled {
    // General queries share one scratch borrow per serial batch or Rayon chunk.
    fn batch_witness<T>(
        &self,
        texts: &[&str],
        output: &mut [T],
        literal: impl Fn(&str) -> T,
        project: impl Fn(Option<RuleId>) -> T,
    ) {
        if self.literal_queries() {
            return map(texts, output, literal);
        }
        super::SCRATCH.with_borrow_mut(|scratch| {
            map(texts, output, |text| {
                if text.is_empty() {
                    return project(None);
                }
                observe!(GeneralQueries);
                project(self.any(text, scratch))
            });
        });
    }
}

const MIN_BATCH: usize = 8;

fn eligible<'a>(
    texts: &[&str],
    compiled: &'a Compiled,
) -> Option<(&'a crate::compiler::PackedRules, BatchDfa<'a>)> {
    if texts.len() < MIN_BATCH {
        return None;
    }
    let rules = compiled.plain_rules()?;
    let batch = rules.batch_dfa()?;
    // Long split dictionaries save more work by skipping irrelevant runs.
    if matches!(rules.scan, crate::compiler::PlainIndex::Split(_))
        && texts.iter().all(|text| text.len() >= MIN_BLOCK_BYTES)
    {
        return None;
    }
    Some((rules, batch))
}

pub(crate) fn exists(texts: &[&str], compiled: &Compiled, output: &mut [bool]) {
    let Some((_, batch)) = eligible(texts, compiled) else {
        return compiled.batch_witness(
            texts,
            output,
            |text| compiled.is_match(text),
            |id| id.is_some(),
        );
    };
    batch.first(texts, output, |_| true);
}

pub(crate) fn find_any(texts: &[&str], compiled: &Compiled, output: &mut [Option<RuleId>]) {
    let Some((rules, batch)) = eligible(texts, compiled) else {
        return compiled.batch_witness(texts, output, |text| compiled.find_any(text), |id| id);
    };
    batch.first(texts, output, |pattern| Some(rules.id(pattern)));
}

pub(crate) fn uses_lanes(texts: &[&str], compiled: &Compiled) -> bool {
    exhaustive(texts, compiled).is_some()
}

fn exhaustive<'a>(
    texts: &[&str],
    compiled: &'a Compiled,
) -> Option<(&'a crate::compiler::PackedRules, BatchDfa<'a>)> {
    let pair = eligible(texts, compiled)?;
    texts
        .iter()
        .any(|text| text.len() < MIN_BLOCK_BYTES)
        .then_some(pair)
}

pub(crate) fn collect<'t, T>(
    texts: &[&'t str],
    compiled: &Compiled,
    output: &mut [Vec<T>],
    fallback: impl Fn(&'t str) -> Vec<T>,
    result: impl Fn(RuleId, usize, usize) -> T,
) {
    let Some((rules, batch)) = exhaustive(texts, compiled) else {
        return map(texts, output, fallback);
    };
    for (slot, &doc) in output.iter_mut().zip(texts) {
        if doc.len() >= MIN_BLOCK_BYTES {
            *slot = fallback(doc);
        }
    }
    let mut bits: [Bitmap; 4] = Default::default();
    let mut seen = bits.each_mut().map(|bits| Seen::new(rules.len(), bits));
    batch.visit(texts, |lane, id, pattern, start, end| {
        if output[id].is_empty() {
            seen[lane].reset();
        }
        if seen[lane].insert(pattern) {
            output[id].push(result(rules.id(pattern), start, end));
        }
        output[id].len() == rules.len()
    });
}

#[cfg(test)]
#[path = "../../tests/unit/query/batch.rs"]
mod tests;
