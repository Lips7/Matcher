//! A batch of plain literals shares one immutable DFA across all workers.

use aho_corasick::{
    automaton::{Automaton, StateID},
    dfa::DFA,
};

use super::Rows;
use crate::{
    Compiled, SimpleResult,
    query::Seen,
    search::{BatchDfa, MIN_BLOCK_BYTES},
};

const MIN_BATCH: usize = 8;

// Early queries always use the primary scanner.
fn eligible<'a, 't>(texts: impl Rows<'t>, compiled: &'a Compiled) -> Option<BatchDfa<'a>> {
    if texts.rows().len() < MIN_BATCH {
        return None;
    }
    compiled.plain_rules()?;
    compiled.groups[0].index.batch_dfa()
}

// A document retires at its first matching state. Both queries use the
// same traversal; find selects the native first pattern at that state.
fn first<'t, T>(
    batch: BatchDfa<'_>,
    texts: impl Rows<'t>,
    output: &mut [T],
    result: impl Fn(&DFA, StateID) -> T,
) {
    batch.scan::<false>(texts.rows(), |_, id, dfa, state| {
        output[id] = result(dfa, state);
        true
    });
}

pub(crate) fn exists<'t>(texts: impl Rows<'t>, compiled: &Compiled, output: &mut [bool]) -> bool {
    let Some(batch) = eligible(texts, compiled) else {
        return false;
    };
    first(batch, texts, output, |_, _| true);
    true
}

pub(crate) fn find<'a, 't>(
    texts: impl Rows<'t>,
    compiled: &'a Compiled,
    output: &mut [Option<SimpleResult<'a>>],
) -> bool {
    let Some(batch) = eligible(texts, compiled) else {
        return false;
    };
    let Some(rules) = compiled.plain_rules() else {
        return false;
    };
    first(batch, texts, output, |dfa, state| {
        Some(rules.matching(dfa.match_pattern(state, 0).as_usize()))
    });
    true
}

pub(super) fn exhaustive<'a, 't>(
    texts: impl Rows<'t>,
    compiled: &'a Compiled,
) -> Option<(&'a crate::compiler::PackedRules, BatchDfa<'a>)> {
    if texts.rows().len() < MIN_BATCH {
        return None;
    }
    let rules = compiled.plain_rules()?;
    let batch = rules
        .exhaustive_index(&compiled.groups[0].index)
        .batch_dfa()?;
    // Long documents already interleave their own lanes in the fallback.
    texts
        .rows()
        .any(|text| text.len() < MIN_BLOCK_BYTES)
        .then_some((rules, batch))
}

pub(crate) fn process<'a, 't>(
    texts: impl Rows<'t>,
    compiled: &'a Compiled,
    output: &mut [Vec<SimpleResult<'a>>],
    fallback: impl Fn(&'t str) -> Vec<SimpleResult<'a>>,
) -> bool {
    let Some((rules, batch)) = exhaustive(texts, compiled) else {
        return false;
    };
    for (slot, doc) in output.iter_mut().zip(texts.rows()) {
        if doc.len() >= MIN_BLOCK_BYTES {
            *slot = fallback(doc);
        }
    }
    let mut bits: [Vec<u64>; 4] = std::array::from_fn(|_| Vec::new());
    let mut seen = bits.each_mut().map(|bits| Seen::new(rules.len(), bits));
    batch.scan::<true>(texts.rows(), |lane, id, dfa, state| {
        if output[id].is_empty() {
            seen[lane].reset();
        }
        for i in 0..dfa.match_len(state) {
            let pattern = dfa.match_pattern(state, i).as_usize();
            if seen[lane].insert(pattern) {
                output[id].push(rules.matching(pattern));
            }
        }
        output[id].len() == rules.len()
    });
    true
}

#[cfg(test)]
mod tests {
    use crate::{ProcessType, SimpleMatcher};

    #[test]
    fn non_ascii_starts_skip_only_the_prefix_of_each_document() {
        let words = [
            "中文", "国", "天气", "音乐", "播放", "查询", "提醒", "日历", "一", "地", "花", "电",
            "问", "火", "金", "水",
        ];
        let matcher = words
            .iter()
            .enumerate()
            .fold(SimpleMatcher::builder(), |b, (i, w)| {
                b.add_word(ProcessType::None, i as u32, *w)
            })
            .build()
            .unwrap();
        assert!(matcher.compiled.groups[0].index.batch_dfa().is_some());
        let late = format!("{}中文", "x".repeat(8192));
        let mixed = format!("{}播放音乐", "x".repeat(129));
        let docs = [
            "", "abc", "中", "文", "天气", &mixed, "音乐", &late, "abc火", "电", "x",
        ];
        assert_eq!(
            matcher.batch_is_match(&docs),
            docs.map(|s| matcher.is_match(s))
        );
        assert_eq!(
            matcher.batch_find_match(&docs),
            docs.map(|s| matcher.find_match(s))
        );
        assert_eq!(
            matcher.batch_process(&docs),
            docs.map(|s| matcher.process(s))
        );
    }

    #[test]
    fn find_preserves_native_first_match_and_fallback() {
        let mut words: Vec<String> = ["a", "ab", "b", "abc", "bc", "中abc", "中"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        words.extend((0..128).map(|i| format!("word{i:03}")));
        let matcher = words
            .iter()
            .enumerate()
            .fold(SimpleMatcher::builder(), |b, (i, word)| {
                b.add_word(ProcessType::None, 10 + (i as u32) * 7, word)
            })
            .build()
            .unwrap();
        assert!(matcher.compiled.groups[0].index.batch_dfa().is_some());
        let docs = [
            "abc", "中abc", "", "word127", "no match", "babc", "ab", "abcabc", "中", "word000",
        ];
        for n in [0, 1, 7, 8, docs.len()] {
            let expected: Vec<_> = docs[..n]
                .iter()
                .map(|doc| matcher.find_match(doc))
                .collect();
            assert_eq!(matcher.batch_find_match(&docs[..n]), expected);
        }
        let general = SimpleMatcher::builder()
            .add_word(ProcessType::Normalize, 123, "abc")
            .build()
            .unwrap();
        let expected: Vec<_> = docs.iter().map(|doc| general.find_match(doc)).collect();
        assert_eq!(general.batch_find_match(&docs), expected);
    }
}
