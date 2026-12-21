//! Conservative index selection based on dictionary shape and DFA cost.

pub(super) const SMALL_DICTIONARY: usize = 100;
const MAX_DFA_PATTERNS: usize = 32_768;
const MAX_DFA_TRANSITION_BYTES: usize = 10 * 1_024 * 1_024;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Plan {
    Auto,
    Dfa,
    Charwise(Option<char>),
    Bytewise,
}

pub(super) fn select(literals: &[&str]) -> Plan {
    // Small dictionaries can use the same lane scans as larger DFAs.
    if literals.len() <= SMALL_DICTIONARY {
        return if literals.len() > 1 && dfa_fits(literals, false) {
            Plan::Dfa
        } else {
            Plan::Auto
        };
    }
    if literals[0].as_bytes().first().is_some_and(u8::is_ascii) {
        let bytewise = || {
            literals.len() <= u32::MAX as usize
                && literals
                    .iter()
                    .all(|s| !s.is_empty() && s.len() <= u32::MAX as usize)
                && has_disjoint_literals(literals)
        };
        if literals.len() >= 16_384 && literals.iter().all(|s| s.is_ascii()) && bytewise() {
            return Plan::Bytewise;
        }
        if literals.len() <= MAX_DFA_PATTERNS && dfa_fits(literals, false) {
            return Plan::Dfa;
        }
        // Sorted UTF-8 puts non-ASCII starts last. A mixed dictionary
        // outside the DFA budget benefits from one transition per CJK scalar.
        return if literals
            .last()
            .is_some_and(|s| s.as_bytes().first().is_some_and(|b| !b.is_ascii()))
            && bytewise()
        {
            let split = literals.partition_point(|s| s.as_bytes()[0].is_ascii());
            let tail = &literals[split..];
            if dense_initials(tail)
                && cjk_eligible(tail)
                && literals[..split].iter().all(|s| s.is_ascii())
            {
                Plan::Charwise(None)
            } else {
                Plan::Bytewise
            }
        } else {
            Plan::Auto
        };
    }
    if literals.len() >= 128 && literals.len() <= u32::MAX as usize && cjk_eligible(literals) {
        if has_disjoint_literals(literals) || disjoint_characters(literals) {
            return Plan::Charwise(None);
        }
        if dense_initials(literals)
            && let Some(last) = literals[0].chars().next_back()
            && !last.is_ascii()
            && literals.iter().all(|s| s.ends_with(last))
        {
            return Plan::Charwise(Some(last));
        }
    }
    Plan::Auto
}

pub(super) fn folded_plan(literals: &[&str]) -> Option<Plan> {
    if literals.len() <= MAX_DFA_PATTERNS && dfa_fits(literals, true) {
        Some(Plan::Dfa)
    } else {
        (literals.len() <= 64).then_some(Plan::Auto)
    }
}

fn dfa_fits(literals: &[&str], folded: bool) -> bool {
    fits_budget(literals, folded, MAX_DFA_TRANSITION_BYTES)
}

/// Aho-Corasick byte classes split at each used byte and the preceding byte.
/// Counting the suffix after each shared prefix bounds new trie states even in
/// arbitrary order. Case folding adds both ASCII letter classes.
pub(super) fn fits_budget(literals: &[&str], folded: bool, budget: usize) -> bool {
    let mut boundaries = [false; 256];
    let mut states = 4usize;
    let mut previous: &[u8] = &[];
    for literal in literals {
        if literal.is_empty() {
            return false;
        }
        let bytes = literal.as_bytes();
        let shared = previous
            .iter()
            .zip(bytes)
            .take_while(|(a, b)| a == b)
            .count();
        let Some(next) = states.checked_add(bytes.len() - shared) else {
            return false;
        };
        states = next;
        previous = bytes;
        for &byte in &bytes[shared..] {
            let mut mark = |byte| {
                let b = usize::from(byte);
                if b > 0 {
                    boundaries[b - 1] = true;
                }
                boundaries[b] = true;
            };
            mark(byte);
            if folded && byte.is_ascii_lowercase() {
                mark(byte.to_ascii_uppercase());
            }
        }
    }
    let stride = (boundaries.iter().filter(|&&set| set).count() + 1).next_power_of_two();
    states
        .checked_mul(stride)
        .and_then(|n| n.checked_mul(size_of::<u32>()))
        .is_some_and(|bytes| bytes <= budget)
}

pub(super) fn dense_initials(literals: &[&str]) -> bool {
    literals
        .chunk_by(|a, b| a.chars().next() == b.chars().next())
        .nth(super::charwise::MIN_STREAM_DENSE_INITIALS - 1)
        .is_some()
}

fn cjk_eligible(literals: &[&str]) -> bool {
    for literal in literals {
        if literal.len() > u32::MAX as usize {
            return false;
        }
        let Some(first) = literal.chars().next() else {
            return false;
        };
        if !is_cjk(first) {
            return false;
        }
        let mut chars = 0usize;
        let mut cjk = 0usize;
        for ch in literal.chars() {
            if ch as u32 > 0xffff {
                return false;
            }
            chars += 1;
            cjk += usize::from(is_cjk(ch));
        }
        if cjk < chars.div_ceil(2) {
            return false;
        }
    }
    true
}

// Unrelated CJK characters often share a leading UTF-8 byte. Look for
// four literals with no shared scalar before relying on byte filtering.
fn disjoint_characters(literals: &[&str]) -> bool {
    let mut used = std::collections::HashSet::new();
    let mut count = 0;
    for literal in literals {
        if literal.chars().any(|c| used.contains(&c)) {
            continue;
        }
        count += 1;
        if count == 4 {
            return true;
        }
        used.extend(literal.chars());
    }
    false
}

fn has_disjoint_literals(literals: &[&str]) -> bool {
    four_disjoint(literals.iter().copied())
        || four_disjoint(
            literals
                .iter()
                .copied()
                .filter(|literal| literal.len() <= 6),
        )
}

// Four disjoint byte sets cannot be covered by a prefilter using at most
// three bytes. The greedy proof may decline a suitable dictionary safely.
fn four_disjoint<'a>(literals: impl Iterator<Item = &'a str>) -> bool {
    let mut used = [0u64; 4];
    let mut count = 0;
    for literal in literals {
        let mut bytes = [0u64; 4];
        for &byte in literal.as_bytes() {
            bytes[usize::from(byte / 64)] |= 1 << (byte % 64);
        }
        if bytes.iter().zip(used).all(|(a, b)| a & b == 0) {
            count += 1;
            if count == 4 {
                return true;
            }
            for (a, b) in used.iter_mut().zip(bytes) {
                *a |= b;
            }
        }
    }
    false
}

fn is_cjk(ch: char) -> bool {
    matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
        | '\u{3040}'..='\u{30ff}' | '\u{ac00}'..='\u{d7af}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_dense_cjk_uses_full_character_scan() {
        use std::ops::ControlFlow;

        use aho_corasick::AhoCorasick;

        use crate::search::Index;
        let mut words = ["aa", "aaaa", "bbbb", "cccc", "dddd"]
            .map(str::to_owned)
            .to_vec();
        words.extend((0..4096).map(|i| {
            let ch = char::from_u32(0x4e00 + i).unwrap();
            format!("{ch}词语")
        }));
        words.sort_unstable();
        let refs = words.iter().map(String::as_str).collect::<Vec<_>>();
        assert_eq!(select(&refs), Plan::Charwise(None));
        let index = Index::build(&refs, false).unwrap();
        assert!(matches!(&index, Index::Charwise(inner) if inner.ascii_start()));
        let reference = AhoCorasick::new(&refs).unwrap();
        for text in [
            String::new(),
            "nothing ASCII".into(),
            "aaaa bbbb cccc dddd".into(),
            format!("😀aa{}词语bbbb", char::from_u32(0x4e00 + 42).unwrap()),
            format!("{}aaaa", "x".repeat(8192)),
            format!("{}词语", char::from_u32(0x4e00 + 4095).unwrap()),
        ] {
            assert_eq!(index.is_match(&text), reference.is_match(&text));
            assert_eq!(
                index.first_pattern(&text),
                reference.find(&text).map(|m| m.pattern().as_usize())
            );
            let mut got = Vec::new();
            let _: ControlFlow<()> = index.occurrences(&text, |id, span| {
                got.push((id, span.start, span.end));
                ControlFlow::Continue(())
            });
            let mut expected = reference
                .find_overlapping_iter(&text)
                .map(|m| (m.pattern().as_usize(), m.start(), m.end()))
                .collect::<Vec<_>>();
            got.sort_unstable();
            expected.sort_unstable();
            assert_eq!(got, expected);
        }
    }

    #[test]
    fn small_dictionaries_still_respect_transition_cost() {
        assert_eq!(select(&["天气", "音乐"]), Plan::Dfa);
        let long = "abcdefghijklmnopqrstuvwxyz".repeat(4_000);
        let words = ["a", long.as_str()];
        assert_eq!(select(&words), Plan::Auto);
        assert_eq!(folded_plan(&words), Some(Plan::Auto));
    }

    #[test]
    fn selection_and_budget() {
        let words: Vec<_> = (0..8_193).map(|i| format!("word{i}")).collect();
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        assert_eq!(select(&refs[..100]), Plan::Dfa);
        assert_eq!(select(&refs[..128]), Plan::Dfa);
        assert_eq!(select(&refs), Plan::Dfa);
        let shared: Vec<_> = (0..16_384).map(|i| format!("word-{i:06}!")).collect();
        assert_eq!(
            select(&shared.iter().map(String::as_str).collect::<Vec<_>>()),
            Plan::Dfa
        );
        assert_eq!(select(&vec!["a"; MAX_DFA_PATTERNS]), Plan::Dfa);
        assert_eq!(select(&vec!["a"; MAX_DFA_PATTERNS + 1]), Plan::Auto);
        assert_eq!(folded_plan(&refs[..128]), Some(Plan::Dfa));
        assert_eq!(folded_plan(&refs[..100]), Some(Plan::Dfa));
        let long: Vec<_> = (0..128)
            .map(|i| format!("{}{}", "a".repeat(4_000), i))
            .collect();
        assert_eq!(
            select(&long.iter().map(String::as_str).collect::<Vec<_>>()),
            Plan::Dfa
        );
        let large: Vec<_> = (0..128)
            .map(|i| format!("{i:04}{}", "x".repeat(4_000)))
            .collect();
        assert_eq!(
            select(&large.iter().map(String::as_str).collect::<Vec<_>>()),
            Plan::Auto
        );
        let large_mixed: Vec<_> = (0..128)
            .map(|i| format!("word{i:03}中{}", "x".repeat(4_000)))
            .collect();
        assert_eq!(
            select(&large_mixed.iter().map(String::as_str).collect::<Vec<_>>()),
            Plan::Auto
        );
        let mixed: Vec<_> = (0..128).map(|i| format!("word{i}中")).collect();
        assert_eq!(
            select(&mixed.iter().map(String::as_str).collect::<Vec<_>>()),
            Plan::Dfa
        );
    }

    #[test]
    fn cjk_requires_disjoint_bmp_literals() {
        let mut words: Vec<String> = (0..128)
            .map(|i| format!("一{}", char::from_u32(0x4e00 + i).unwrap()))
            .collect();
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        assert_eq!(select(&refs), Plan::Auto);
        words[..4].clone_from_slice(&["一", "偁", "悂", "烃"].map(str::to_owned));
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        assert_eq!(select(&refs), Plan::Charwise(None));
        words[7].push('𠀀');
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        assert_eq!(select(&refs), Plan::Auto);
    }

    #[test]
    fn independent_cjk_words_can_share_the_same_leading_byte() {
        let words: Vec<_> = (0..128)
            .map(|i| {
                let c = char::from_u32(0x4e00 + i).unwrap();
                format!("{c}{c}")
            })
            .collect();
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        assert!(!super::has_disjoint_literals(&refs));
        assert_eq!(select(&refs), Plan::Charwise(None));

        let matcher = refs
            .iter()
            .enumerate()
            .fold(crate::SimpleMatcher::builder(), |builder, (id, word)| {
                builder.add_word(crate::ProcessType::NONE, id as u32, *word)
            })
            .build()
            .unwrap();
        let text = "a一一一丁丁";
        let first = matcher.find_first_match(text).unwrap();
        assert_eq!((first.start, first.end, first.result.word_id), (1, 7, 0));
        assert_eq!(matcher.process(text).len(), 2);
        assert_eq!(
            matcher.batch_is_match(&[text, "一丁", ""]),
            [true, false, false]
        );
    }

    #[test]
    fn folded_budget_accounts_for_uppercase_classes() {
        let words: Vec<_> = (0..128)
            .map(|i| format!("{i:03}{}", "abcdefghijklmnopqrstuvwxyz".repeat(10)))
            .collect();
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        assert!(dfa_fits(&refs, false));
        assert!(!dfa_fits(&refs, true));
        assert_eq!(folded_plan(&refs), None);
    }
    #[test]
    fn requested_kind_and_fallback_preserve_hits() {
        use aho_corasick::{AhoCorasick, AhoCorasickKind};

        use crate::search::Index;

        let words: Vec<_> = (0..128).map(|i| format!("word{i}")).collect();
        let refs: Vec<_> = words.iter().map(String::as_str).collect();
        let index = Index::build(&refs, false).unwrap();
        assert!(matches!(&index, Index::Automaton { index, .. }
            if index.kind() == AhoCorasickKind::DFA));
        let reference = AhoCorasick::new(&refs).unwrap();
        for text in ["word123word12", "🙂word0 word127", "missing"] {
            assert_eq!(index.is_match(text), reference.is_match(text));
            let mut actual = Vec::new();
            let _ = index.occurrences(text, |id, span| {
                actual.push((id, span));
                std::ops::ControlFlow::<()>::Continue(())
            });
            let expected: Vec<_> = reference
                .find_overlapping_iter(text)
                .map(|m| (m.pattern().as_usize(), m.range()))
                .collect();
            assert_eq!(actual, expected);
        }

        let mixed: Vec<_> = words.iter().map(|w| format!("{w}中")).collect();
        let refs: Vec<_> = mixed.iter().map(String::as_str).collect();
        assert_eq!(select(&refs), Plan::Dfa);
        assert!(matches!(
            Index::build(&refs, false).unwrap(),
            Index::Automaton { .. }
        ));
    }
}
