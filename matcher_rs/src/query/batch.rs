use crate::{
    Match, RuleId,
    compiler::Compiled,
    query::{LITERAL_BITS, Seen},
    search::{BatchAction, BatchDfa, MIN_BLOCK_BYTES},
};

fn map<'a, T>(texts: &[&'a str], output: &mut [T], mut f: impl FnMut(&'a str) -> T) {
    for (slot, &text) in output.iter_mut().zip(texts) {
        *slot = f(text);
    }
}

impl Compiled {
    // General queries share one scratch borrow per batch.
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
                project(self.any(text, scratch))
            });
        });
    }
}

const MIN_BATCH: usize = 8;

fn eligible<'a, const SHORT_ROWS: usize>(
    texts: &[&str],
    compiled: &'a Compiled,
) -> Option<(&'a crate::compiler::PackedRules, BatchDfa<'a>, bool)> {
    if texts.len() < MIN_BATCH {
        return None;
    }
    let rules = compiled.plain_rules()?;
    // Only exhaustive queries pay for the longer selectivity probe.
    let batch = if SHORT_ROWS == 1 {
        rules.exhaustive_batch_dfa(texts)?
    } else {
        rules.batch_dfa()?
    };
    // Position queries need a full group. Exhaustive scans can collect individual rows.
    if SHORT_ROWS > 0 {
        texts
            .iter()
            .filter(|text| (1..MIN_BLOCK_BYTES).contains(&text.len()))
            .nth(SHORT_ROWS - 1)?;
    } else if matches!(rules.scan, crate::compiler::PlainIndex::Split(_))
        && texts.iter().all(|text| text.len() >= MIN_BLOCK_BYTES)
    {
        return None;
    }
    let vector = rules.vectorized() && batch.vector_rows(texts);
    if vector && rules.prefer_rows(texts) {
        return None;
    }
    Some((rules, batch, vector))
}

pub(crate) fn exists(texts: &[&str], compiled: &Compiled, output: &mut [bool]) {
    let Some((rules, batch, vector)) = eligible::<0>(texts, compiled) else {
        return compiled.batch_witness(
            texts,
            output,
            |text| compiled.is_match(text),
            |id| id.is_some(),
        );
    };
    if !vector {
        return batch.exists(texts, output);
    }
    batch.first(
        texts,
        output,
        |_| true,
        Some(|s: &str| rules.any_pattern::<true>(s)),
    );
}

pub(crate) fn find_any(texts: &[&str], compiled: &Compiled, output: &mut [Option<RuleId>]) {
    let Some((rules, batch, vector)) = eligible::<0>(texts, compiled) else {
        return compiled.batch_witness(texts, output, |text| compiled.find_any(text), |id| id);
    };
    batch.first(
        texts,
        output,
        |pattern| Some(rules.id(pattern)),
        vector.then_some(|s: &str| rules.any_pattern::<true>(s)),
    );
}

pub(crate) fn find(texts: &[&str], compiled: &Compiled) -> Vec<Option<Match>> {
    let Some((rules, batch, _)) = eligible::<4>(texts, compiled) else {
        return texts.iter().map(|text| compiled.find(text)).collect();
    };
    let mut output: Vec<_> = texts
        .iter()
        .map(|text| {
            if text.len() >= MIN_BLOCK_BYTES {
                compiled.find(text)
            } else {
                None
            }
        })
        .collect();
    batch.earliest(texts, |row, hit| {
        output[row] = Some(Match {
            id: rules.id(hit.pattern),
            start: hit.start,
            end: hit.end,
        });
    });
    output
}

pub(crate) fn collect<'t, T>(
    texts: &[&'t str],
    compiled: &Compiled,
    output: &mut Vec<Vec<T>>,
    fallback: impl Fn(&'t str, &mut Vec<T>),
    result: impl Fn(RuleId, usize, usize) -> T,
) {
    output.resize_with(texts.len(), Vec::new);
    let Some((rules, batch, _)) = eligible::<1>(texts, compiled) else {
        for (slot, &doc) in output.iter_mut().zip(texts) {
            fallback(doc, slot);
        }
        return;
    };
    for (slot, &doc) in output.iter_mut().zip(texts) {
        if doc.len() >= MIN_BLOCK_BYTES {
            fallback(doc, slot);
        } else {
            slot.clear();
        }
    }
    // The single-row fallback can borrow this scratch too. Finish it
    // before reusing the thread's bitmaps for the interleaved rows.
    LITERAL_BITS.with_borrow_mut(|bits| {
        let mut seen = bits
            .rules
            .each_mut()
            .map(|bits| Seen::new(rules.len(), bits));
        batch.visit(texts, |lane, id, pattern, start, end| {
            let row = &mut output[id];
            if row.is_empty() {
                seen[lane].restart(pattern);
            } else if !seen[lane].insert(pattern) {
                return BatchAction::SkipSuffixes;
            }
            row.push(result(rules.id(pattern), start, end));
            if row.len() == rules.len() {
                BatchAction::Retire
            } else {
                BatchAction::Continue
            }
        });
    });
}

#[cfg(test)]
#[path = "../../tests/unit/query/batch.rs"]
mod tests;
