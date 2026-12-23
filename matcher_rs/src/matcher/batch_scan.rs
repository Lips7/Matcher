use aho_corasick::{
    automaton::{Automaton, StateID},
    dfa::DFA,
};

use crate::{
    Compiled, RuleId,
    query::{Bitmap, Seen},
    search::{BatchDfa, MIN_BLOCK_BYTES},
};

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

// A document retires at its first matching state. Both queries use the
// same traversal; find selects the native first pattern at that state.
fn first<T>(
    batch: BatchDfa<'_>,
    texts: &[&str],
    output: &mut [T],
    result: impl Fn(&DFA, StateID) -> T,
) {
    batch.scan::<false>(texts, |_, id, dfa, state, _| {
        output[id] = result(dfa, state);
        true
    });
}

pub(super) fn exists(texts: &[&str], compiled: &Compiled, output: &mut [bool]) -> bool {
    let Some((_, batch)) = eligible(texts, compiled) else {
        return false;
    };
    first(batch, texts, output, |_, _| true);
    true
}

pub(super) fn find_any(texts: &[&str], compiled: &Compiled, output: &mut [Option<RuleId>]) -> bool {
    let Some((rules, batch)) = eligible(texts, compiled) else {
        return false;
    };
    first(batch, texts, output, |dfa, state| {
        Some(rules.id(dfa.match_pattern(state, 0).as_usize()))
    });
    true
}

pub(super) fn exhaustive<'a>(
    texts: &[&str],
    compiled: &'a Compiled,
) -> Option<(&'a crate::compiler::PackedRules, BatchDfa<'a>)> {
    let pair = eligible(texts, compiled)?;
    texts
        .iter()
        .any(|text| text.len() < MIN_BLOCK_BYTES)
        .then_some(pair)
}

pub(super) fn collect<'t, T>(
    texts: &[&'t str],
    compiled: &Compiled,
    output: &mut [Vec<T>],
    fallback: impl Fn(&'t str) -> Vec<T>,
    result: impl Fn(RuleId, usize, usize) -> T,
) -> bool {
    let Some((rules, batch)) = exhaustive(texts, compiled) else {
        return false;
    };
    for (slot, &doc) in output.iter_mut().zip(texts) {
        if doc.len() >= MIN_BLOCK_BYTES {
            *slot = fallback(doc);
        }
    }
    let mut bits: [Bitmap; 4] = Default::default();
    let mut seen = bits.each_mut().map(|bits| Seen::new(rules.len(), bits));
    batch.scan::<true>(texts, |lane, id, dfa, state, end| {
        if output[id].is_empty() {
            seen[lane].reset();
        }
        for i in 0..dfa.match_len(state) {
            let pid = dfa.match_pattern(state, i);
            let pattern = pid.as_usize();
            if seen[lane].insert(pattern) {
                output[id].push(result(rules.id(pattern), end - dfa.pattern_len(pid), end));
            }
        }
        output[id].len() == rules.len()
    });
    true
}

#[cfg(test)]
#[path = "../../tests/unit/matcher/batch_scan.rs"]
mod tests;
