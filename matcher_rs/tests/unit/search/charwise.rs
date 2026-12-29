use aho_corasick::AhoCorasick;

use super::*;
use crate::search::Index;

#[test]
fn pair_filter_preserves_collisions_overlaps_and_offsets() {
    if crate::search::simd::Backend::detect().is_none() {
        return;
    }
    // These first two pairs map to the same slot with different tags.
    let literals = [
        "一一",
        "乀乀",
        "一一一",
        "中文",
        "文字",
        "中文字",
        "한글",
        "あい",
    ];
    let index = Charwise::build(&literals, None).unwrap();
    assert!(matches!(index.start, CharStart::Pair(_)));
    let index = Index::Charwise(index);
    let reference = AhoCorasick::new(literals).unwrap();
    for pad in 0..48 {
        for tail in [0, 1, 14, 15, 16, 31] {
            for hit in ["", "一一一", "乀乀", "中文字", "あい", "한글"] {
                let text = format!("abc😀é{}{hit}{}", "x".repeat(pad), "y".repeat(tail));
                let expected = reference
                    .find_overlapping_iter(&text)
                    .map(|m| (m.pattern().as_usize(), m.range()))
                    .collect::<Vec<_>>();
                let mut actual = Vec::new();
                let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
                    actual.push((id, range));
                    ControlFlow::Continue(())
                });
                assert_eq!(actual, expected, "{text}");
                assert_eq!(index.is_match(&text), !expected.is_empty());
            }
        }
    }
    for invalid in ["字", "a字", "😀字", "字é", "字😀"] {
        assert!(PairFilter::build(&["中文", invalid]).is_none());
    }
}

#[test]
fn overlaps_offsets_and_early_exit_match_the_byte_automaton() {
    let mut words = ["一", "偁", "悂", "烃"].map(str::to_owned).to_vec();
    words.extend((0..4_096).map(|i| {
        let first = char::from_u32(0x4e00 + i * 5).unwrap();
        format!("{first}中文{}", if i % 2 == 0 { "" } else { "字" })
    }));
    words.extend(["中文".into(), "文".into(), "中文字".into()]);
    let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
    let index = Index::build(&literals, false).unwrap();
    assert!(matches!(index, Index::Charwise(_)));
    let reference = AhoCorasick::new(&literals).unwrap();
    let long = format!(
        "{}{}中文字😀𠀀{}{}",
        "a".repeat(99_000),
        words[0],
        words[4_095],
        "中文字".repeat(50)
    );
    for text in ["ASCII only", "中文字", "😀𠀀中文字", &long] {
        assert_eq!(index.is_match(text), reference.is_match(text));
        let expected = reference
            .find_overlapping_iter(text)
            .map(|hit| (hit.pattern().as_usize(), hit.range()))
            .collect::<Vec<_>>();
        let mut actual = Vec::new();
        let _: ControlFlow<()> = index.occurrences(text, |id, span| {
            actual.push((id, span));
            ControlFlow::Continue(())
        });
        assert_eq!(actual, expected);
        let stopped = index.occurrences(text, |id, span| ControlFlow::Break((id, span)));
        assert_eq!(stopped.break_value(), expected.first().cloned());
    }
}

#[test]
fn shared_suffix_selects_charwise_with_byte_fallbacks() {
    let mut words = (0..4_096)
        .map(|i| format!("{}域服务站", char::from_u32(0x4e00 + i * 5).unwrap()))
        .collect::<Vec<_>>();
    let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
    assert!(matches!(
        Index::build(&literals, false).unwrap(),
        Index::Charwise(_)
    ));
    words.push("中服务台".into());
    let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
    assert!(matches!(
        Index::build(&literals, false).unwrap(),
        Index::Automaton { .. }
    ));
    words.pop();
    words.push("中𠀀服务站".into());
    let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
    assert!(matches!(
        Index::build(&literals, false).unwrap(),
        Index::Automaton { .. }
    ));
}

#[test]
fn required_suffix_preserves_overlaps_and_utf8_offsets() {
    let mut words = (0..4_096)
        .map(|i| format!("{}域服务站", char::from_u32(0x4e00 + i * 5).unwrap()))
        .collect::<Vec<_>>();
    words.push("服务站".into());
    words.sort_unstable();
    let literals = words.iter().map(String::as_str).collect::<Vec<_>>();
    let index = Index::build(&literals, false).unwrap();
    let Index::Charwise(ref charwise) = index else {
        panic!("expected suffix-aware charwise index")
    };
    assert!(
        matches!(&charwise.start, super::CharStart::Suffix(f) if f.needle() == "务站".as_bytes())
    );
    let reference = AhoCorasick::new(&literals).unwrap();
    for text in [
        // The first suffix can be a complete hit, or just a false lead.
        format!("服务站{}", "x".repeat(4096)),
        format!("站{}{}", "x".repeat(4096), words[100]),
        format!("{}😀站{}服务站", "界".repeat(1_400), words[0]),
        format!("{}{}服务站", "x".repeat(4_097), words[100]),
        format!("{}😀", "界".repeat(1_400)),
        "一域服务站服务站".into(),
    ] {
        assert_eq!(index.is_match(&text), reference.is_match(&text));
        assert_eq!(
            index.first_pattern(&text),
            reference.find(&text).map(|hit| hit.pattern().as_usize())
        );
        let mut actual = Vec::new();
        let _: ControlFlow<()> = index.occurrences(&text, |id, span| {
            actual.push((span.end, span.start, id));
            ControlFlow::Continue(())
        });
        let mut expected = reference
            .find_overlapping_iter(&text)
            .map(|hit| (hit.end(), hit.start(), hit.pattern().as_usize()))
            .collect::<Vec<_>>();
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected);
    }
}

#[test]
fn dense_first_hits_match_slice_reference() {
    let mut words = vec!["一", "偁", "悂", "烃"]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    words.extend(
        (0..MIN_STREAM_DENSE_INITIALS)
            .map(|i| format!("{}词语", char::from_u32(0x4e00 + i as u32 * 5).unwrap())),
    );
    words.sort_unstable();
    let literals: Vec<_> = words.iter().map(String::as_str).collect();
    let index = Index::build(&literals, false).unwrap();
    let Index::Charwise(_) = index else {
        panic!("expected charwise")
    };
    assert!(super::super::plan::dense_initials(&literals));
    let reference = AhoCorasick::new(&literals).unwrap();
    let continuation = "一词语一词语一a";
    assert!(!continuation.is_char_boundary(continuation.len() / 2));
    let ascii_center = "一词语abc一词语";
    assert!(ascii_center.as_bytes()[ascii_center.len() / 2].is_ascii());
    for text in [
        String::new(),
        "ASCII miss".into(),
        "😀无关".into(),
        continuation.into(),
        ascii_center.into(),
        format!("{}一词语", "x".repeat(128)),
    ] {
        let expected = reference.find(&text).map(|hit| hit.pattern().as_usize());
        assert_eq!(index.first_pattern(&text), expected, "{text:?}");
        assert_eq!(index.is_match(&text), expected.is_some(), "{text:?}");
    }
}

#[test]
fn scalar_leads_skip_other_scripts_without_losing_suffixes() {
    use crate::search::plan::{Plan, select};
    for leads in 1..=4 {
        let mut words = std::collections::BTreeSet::from(["אבב".to_owned(), "בב".to_owned()]);
        for &word in &["ББ", "ΣΣ", "طط"][..leads - 1] {
            words.insert(word.to_owned());
        }
        for i in 0.. {
            let a = char::from_u32(0x5d0 + i % 22).unwrap();
            let b = char::from_u32(0x5d0 + i / 22).unwrap();
            words.insert(format!("{a}{b}{a}"));
            if words.len() == 128 {
                break;
            }
        }
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        assert!(matches!(select(&words[..127]), Plan::Auto));
        assert!(matches!(select(&words), Plan::Charwise(None)));
        let index = Index::build(&words, false).unwrap();
        let Index::Charwise(trie) = &index else {
            panic!()
        };
        assert_eq!(matches!(trie.start, CharStart::Leads(_)), leads <= 3);
        let reference = AhoCorasick::new(&words).unwrap();
        for n in [0, 1, 31, 32, 63, 64, 255, 256, 4095, 4096] {
            let prefix = format!("{}{}", "秋".repeat(n / 3), " ".repeat(n % 3));
            assert!(!index.is_match(&prefix));
            let text = format!("{prefix}אבב🙂א🙂בב ББ ΣΣ طط");
            let expected = reference
                .find_overlapping_iter(&text)
                .map(|m| (m.pattern().as_usize(), m.range()))
                .collect::<Vec<_>>();
            let mut got = Vec::new();
            let _: ControlFlow<()> = index.occurrences(&text, |id, range| {
                got.push((id, range));
                ControlFlow::Continue(())
            });
            assert_eq!(got, expected);
            let first = index.earliest_pattern(&text).unwrap();
            assert_eq!((first.start, first.end), (n, n + "אבב".len()));
        }
    }
}
