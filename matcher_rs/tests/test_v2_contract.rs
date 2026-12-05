//! Small, independent reference for the Matcher 2.0 rule contract.
//! The reference shares the public transform tables but no matcher parser,
//! automaton, view planner, or evaluator.

use std::collections::{BTreeMap, BTreeSet};

use matcher_rs::{ProcessType, SimpleMatcherBuilder, text_process};
use proptest::{
    prelude::*,
    test_runner::{Config, RngSeed},
};

type Range = (usize, usize);

fn segments(rule: &str) -> [BTreeMap<&str, usize>; 2] {
    let mut result = [BTreeMap::new(), BTreeMap::new()];
    let mut offset = 0;
    let mut negative = false;
    for (index, operator) in rule.match_indices(['&', '~']) {
        if offset != index {
            *result[usize::from(negative)]
                .entry(&rule[offset..index])
                .or_default() += 1;
        }
        offset = index + 1;
        negative = operator == "~";
    }
    if offset < rule.len() {
        *result[usize::from(negative)]
            .entry(&rule[offset..])
            .or_default() += 1;
    }
    result
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

fn occurrences(word_type: ProcessType, segment: &str, text: &str) -> BTreeSet<Range> {
    let mut hits = BTreeSet::new();
    for alternative in segment.split('|') {
        let left = alternative.starts_with(r"\b");
        let literal = alternative.strip_prefix(r"\b").unwrap_or(alternative);
        let right = literal.ends_with(r"\b");
        let literal = literal.strip_suffix(r"\b").unwrap_or(literal);
        let word = text_process(word_type, literal);
        if word.is_empty() {
            continue;
        }
        for (start, _) in text.char_indices() {
            if !text[start..].starts_with(word.as_ref()) {
                continue;
            }
            let end = start + word.len();
            let bytes = text.as_bytes();
            if left && start > 0 && is_word_byte(bytes[start - 1]) && is_word_byte(bytes[start]) {
                continue;
            }
            if right
                && end < bytes.len()
                && is_word_byte(bytes[end - 1])
                && is_word_byte(bytes[end])
            {
                continue;
            }
            hits.insert((start, end));
        }
    }
    hits
}

fn reference_match(process_type: ProcessType, rule: &str, text: &str) -> bool {
    let [positive, negative] = segments(rule);
    if text.is_empty() || positive.is_empty() {
        return false;
    }
    let process_type = process_type.normalize();
    let word_type = process_type - ProcessType::Delete;
    let full_view = text_process(process_type, text);
    let delete_companion = process_type
        .contains(ProcessType::Delete)
        .then(|| text_process(word_type, text));
    let views = std::iter::once(full_view.as_ref())
        .chain(delete_companion.as_deref())
        .collect::<Vec<_>>();
    let satisfies =
        |view, segment, threshold| occurrences(word_type, segment, view).len() >= threshold;

    views.iter().any(|view| {
        positive
            .iter()
            .all(|(&segment, &n)| satisfies(view, segment, n))
    }) && !views.iter().any(|view| {
        negative
            .iter()
            .any(|(&segment, &n)| satisfies(view, segment, n))
    })
}

// Enumerate all possible endpoints of a proof. A containing interval can
// witness the rule if each positive segment can fill its quota inside it.
fn reference_earliest_raw(rule: &str, text: &str) -> Option<Range> {
    if !reference_match(ProcessType::None, rule, text) {
        return None;
    }
    let [positive, _] = segments(rule);
    let evidence: Vec<_> = positive
        .into_iter()
        .map(|(segment, count)| (occurrences(ProcessType::None, segment, text), count))
        .collect();
    let starts: BTreeSet<_> = evidence
        .iter()
        .flat_map(|(hits, _)| hits)
        .map(|r| r.0)
        .collect();
    let ends: BTreeSet<_> = evidence
        .iter()
        .flat_map(|(hits, _)| hits)
        .map(|r| r.1)
        .collect();
    for start in starts {
        for &end in ends.range(start..) {
            if evidence.iter().all(|(hits, count)| {
                hits.iter()
                    .filter(|&&(hit_start, hit_end)| hit_start >= start && hit_end <= end)
                    .count()
                    >= *count
            }) {
                return Some((start, end));
            }
        }
    }
    None
}

#[test]
fn test_reference_earliest_measures_complete_evidence_in_original_bytes() {
    for (rule, text, expected) in [
        ("foo&baz", "foo bar baz", Some((0, 11))),
        ("bar", "foo bar baz", Some((4, 7))),
        ("foo&foo", "foo foo foo", Some((0, 7))),
        ("aa&aa", "!aaa aa", Some((1, 4))),
        ("foo~later", "foo foo later", None),
        ("中&😀", "!中a😀中", Some((1, 9))),
        ("abcdef|a", "abcdef", Some((0, 1))),
    ] {
        assert_eq!(reference_earliest_raw(rule, text), expected, "{rule:?}");
    }
}

#[test]
fn test_reference_contract_for_normalized_views_and_occurrences() {
    let variant_romanize = ProcessType::VariantNorm | ProcessType::Romanize;
    let romanize_emoji = ProcessType::Romanize | ProcessType::EmojiNorm;

    for (process_type, rule, text, expected) in [
        (ProcessType::None, "x|x&x|x", "x", false),
        (ProcessType::None, "x|x&x|x", "xx", true),
        (ProcessType::None, "aa&aa", "aaa", true),
        (ProcessType::None, "ab&b", "ab", true),
        (ProcessType::None, r"x|\bx\b&x|\bx\b", "x", false),
        (ProcessType::None, "x~x~x", "x", true),
        (ProcessType::None, "x~x~x", "xx", false),
        (ProcessType::None, "x~later", "x comes before later", false),
        (ProcessType::None, "~x", "y", false),
        (ProcessType::None, "x", "", false),
        (ProcessType::Delete, "x&x", "x!", false),
        (ProcessType::Delete, "x&x", "x!x", true),
        (ProcessType::Delete, "ab&a-b", "a-b", false),
        (ProcessType::Delete, "ab~a-b", "a-b", false),
        (ProcessType::Delete, "a-b~ab", "a-b", false),
        (ProcessType::DeleteNormalize, "a-b", "A-B", true),
        (ProcessType::DeleteNormalize, "ab", "A-B", true),
        (
            ProcessType::Delete | ProcessType::EmojiNorm,
            "fire",
            "🔥",
            true,
        ),
        (ProcessType::Normalize, r"\ba|a\b&\ba|a\b", " aB ", false),
        (ProcessType::Normalize, r"\ba|a\b&\ba|a\b", " aB BA ", true),
        (ProcessType::Normalize, r"\ba|a\b&\ba|a\b", " a ", false),
        (variant_romanize, "x&x", "😀x", false),
        (romanize_emoji, "grinning_face", "中😀", true),
    ] {
        assert_eq!(
            reference_match(process_type, rule, text),
            expected,
            "{process_type:?}, {rule:?}, {text:?}",
        );
        if cfg!(feature = "_fixed_plan") {
            for with_boundary in [false, true] {
                let mut builder = SimpleMatcherBuilder::new().add_word(process_type, 1, rule);
                if with_boundary {
                    // An unrelated boundary selects materialization in the
                    // streaming experiment and must leave the answers intact.
                    builder = builder.add_word(ProcessType::None, 2, r"\bnever_a_fixture_match\b");
                }
                let matcher = match builder.build() {
                    Err(matcher_rs::MatcherError::EmptyPatterns) if rule.starts_with('~') => {
                        assert!(!expected);
                        continue;
                    }
                    result => result.unwrap(),
                };
                let context = (process_type, rule, text, with_boundary);
                assert_eq!(matcher.is_match(text), expected, "{context:?}");
                assert_eq!(
                    matcher.find_match(text).map(|hit| hit.word_id),
                    expected.then_some(1),
                    "{context:?}",
                );
                assert_eq!(
                    matcher
                        .process(text)
                        .iter()
                        .map(|hit| hit.word_id)
                        .collect::<Vec<_>>(),
                    if expected { vec![1] } else { vec![] },
                    "{context:?}",
                );
            }
        }
    }
}

proptest! {
    #![proptest_config(Config {
        cases: 128,
        rng_seed: RngSeed::Fixed(0x2080_5eed),
        ..Config::default()
    })]

    #[test]
    fn test_public_queries_against_reference_on_shared_contract(
        text in prop::collection::vec(prop::sample::select(vec!['a', 'b', '中', '！', '😀', ' ']), 0..25),
    ) {
        // These rules have the same semantics under both engines. The separate
        // golden cases above cover the deliberate migration differences.
        let rules = [
            (ProcessType::None, "a&b"),
            (ProcessType::None, "aa&aa"),
            (ProcessType::None, r"\ba\b|中~b~b"),
            (ProcessType::None, "😀&ab"),
            (ProcessType::Delete, "ab~😀"),
        ];
        let text: String = text.into_iter().collect();
        let mut builder = SimpleMatcherBuilder::new();
        let mut expected = Vec::new();
        for (id, (process_type, rule)) in rules.into_iter().enumerate() {
            let id = id as u32;
            builder = builder.add_word(process_type, id, rule);
            if reference_match(process_type, rule, &text) {
                expected.push(id);
            }
        }

        let matcher = builder.build().unwrap();
        let mut actual: Vec<_> = matcher.process(&text).into_iter().map(|r| r.word_id).collect();
        actual.sort_unstable();
        prop_assert_eq!(&actual, &expected);
        prop_assert_eq!(matcher.is_match(&text), !expected.is_empty());
        match matcher.find_match(&text) {
            None => prop_assert!(expected.is_empty()),
            Some(found) => prop_assert!(expected.contains(&found.word_id)),
        }
    }
}

#[cfg(feature = "_fixed_plan")]
#[test]
fn test_first_match_returns_original_utf8_range() {
    let romanize_emoji = ProcessType::Romanize | ProcessType::EmojiNorm;
    for (process_type, rule, text, expected) in [
        (ProcessType::None, "foo&baz", "foo bar baz", Some((0, 11))),
        (ProcessType::None, "foo&foo", "foo foo foo", Some((0, 7))),
        (ProcessType::None, "foo~later", "foo foo later", None),
        (ProcessType::None, "x~x~x", "x", Some((0, 1))),
        (ProcessType::None, "x~x~x", "xx", None),
        (ProcessType::None, "x|x&x|x", "x", None),
        (ProcessType::None, "x", "", None),
        (ProcessType::Delete, "ab", "a-b", Some((0, 3))),
        (ProcessType::Delete, "ab&a-b", "a-b", None),
        (ProcessType::Delete, "ab~a-b", "a-b", None),
        (ProcessType::DeleteNormalize, "a-b", "!A-B", Some((1, 4))),
        (ProcessType::DeleteNormalize, "ab", "!A-B", Some((1, 4))),
        (ProcessType::Normalize, "a", "😀Ａ A", Some((4, 7))),
        (ProcessType::Romanize, "zhong", "😀中国", Some((4, 7))),
        (romanize_emoji, "grinning_face", "中😀", Some((3, 7))),
        (romanize_emoji, "face&zhong", "中😀", Some((0, 7))),
        (
            ProcessType::VariantNorm | ProcessType::Romanize,
            "guo",
            "😀國",
            Some((4, 7)),
        ),
    ] {
        let matcher = SimpleMatcherBuilder::new()
            .add_word(process_type, 1, rule)
            .build()
            .unwrap();
        let found = matcher.find_first_match(text);
        assert_eq!(
            found.as_ref().map(|hit| (hit.start, hit.end)),
            expected,
            "{rule:?}, {text:?}"
        );
        assert_eq!(found.is_some(), matcher.is_match(text));
        if let Some(hit) = found {
            assert_eq!(hit.result.word_id, 1);
            assert_eq!(hit.result.word, rule);
            assert!(text.get(hit.start..hit.end).is_some());
        }
    }
}

#[cfg(feature = "_fixed_plan")]
#[test]
fn test_first_match_breaks_ties_by_end_then_rule_identity() {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::None, 1, "abc")
        .add_word(ProcessType::None, 5, "ab")
        .add_word(ProcessType::None, 6, "ab|bc")
        .add_word(ProcessType::Normalize, 2, "ab")
        .build()
        .unwrap();
    let hit = matcher.find_first_match("abc").unwrap();
    assert_eq!((hit.start, hit.end, hit.result.word_id), (0, 2, 5));
}

#[cfg(feature = "_fixed_plan")]
proptest! {
    #![proptest_config(Config {
        cases: 160,
        rng_seed: RngSeed::Fixed(0x2080_5eed),
        ..Config::default()
    })]

    #[test]
    fn test_first_match_against_exhaustive_original_proofs(
        text in prop::collection::vec(prop::sample::select(vec!['a', 'b', '中', '!', ' ']), 0..20),
        words in prop::collection::vec(
            prop::sample::select(vec!["a", "ab", "a&a", "aa&aa", "a|ab&b", r"\ba|a\b&b", "a~b~b", "中~ab", "b&中"]),
            1..8,
        ),
    ) {
        let text: String = text.into_iter().collect();
        let mut builder = SimpleMatcherBuilder::new();
        let mut expected = None;
        for (id, word) in words.into_iter().enumerate() {
            let id = id as u32;
            builder = builder.add_word(ProcessType::None, id, word);
            if let Some((start, end)) = reference_earliest_raw(word, &text) {
                let rank = (start, end, id);
                expected = Some(expected.map_or(rank, |best: (usize, usize, u32)| best.min(rank)));
            }
        }
        let matcher = builder.build().unwrap();
        let actual = matcher.find_first_match(&text).map(|hit| (hit.start, hit.end, hit.result.word_id));
        prop_assert_eq!(actual, expected);
    }
}
