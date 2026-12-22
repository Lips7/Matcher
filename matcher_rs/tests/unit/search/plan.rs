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
        .fold(crate::Matcher::builder(), |builder, (id, word)| {
            builder.add_expression(id as u32, crate::Transform::NONE, *word)
        })
        .build()
        .unwrap();
    let text = "a一一一丁丁";
    let first = matcher.find(text).unwrap();
    assert_eq!((first.start, first.end, first.id), (1, 7, 0));
    assert_eq!(matcher.match_ids(text).len(), 2);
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
