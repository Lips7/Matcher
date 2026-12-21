//! Independent bounded oracle for transformed text. Mappings here are a small,
//! hand-authored sample; this deliberately does not read production tables.
use std::collections::BTreeSet;

use matcher_rs::{ProcessType as Pt, SimpleMatcher};

#[derive(Clone)]
struct Unit {
    ch: char,
    origin: (usize, usize),
}

#[derive(Clone)]
struct View {
    text: String,
    units: Vec<Unit>,
}

impl View {
    fn original_range(&self, start: usize, end: usize) -> (usize, usize) {
        let starts = self.text[..start].chars().count();
        let ends = self.text[..end].chars().count();
        let selected = &self.units[starts..ends];
        (
            selected.iter().map(|u| u.origin.0).min().unwrap(),
            selected.iter().map(|u| u.origin.1).max().unwrap(),
        )
    }
}

// Small explicit mapping subset, independent of process_map and production
// code.
fn replace(stage: Pt, ch: char) -> Option<&'static str> {
    match (stage, ch) {
        (Pt::NORMALIZE, 'Ａ') => Some("a"),
        (Pt::NORMALIZE, '！') => Some("!"),
        (Pt::NORMALIZE, '，') => Some(","),
        (Pt::VARIANT_NORM, '國') => Some("国"),
        (Pt::DELETE, '-' | '!' | ' ' | ',' | '！' | '，' | '_' | '🔥' | '😊') => Some(""),
        (Pt::ROMANIZE, '中') => Some(" zhong"),
        (Pt::ROMANIZE, '国') => Some(" guo"),
        (Pt::ROMANIZE, '國') => Some(" guo"),
        (Pt::EMOJI_NORM, '🔥') => Some(" fire"),
        (Pt::EMOJI_NORM, '😊') => Some(" smiling_face_with_smiling_eyes"),
        _ => None,
    }
}

fn transformed(text: &str, process: Pt, skip_delete: bool) -> View {
    let mut units: Vec<_> = text
        .char_indices()
        .map(|(start, ch)| Unit {
            ch,
            origin: (start, start + ch.len_utf8()),
        })
        .collect();
    for stage in [
        Pt::VARIANT_NORM,
        Pt::DELETE,
        Pt::NORMALIZE,
        Pt::ROMANIZE,
        Pt::EMOJI_NORM,
    ] {
        if !process.contains(stage) || (skip_delete && stage == Pt::DELETE) {
            continue;
        }
        let mut next = Vec::new();
        for unit in units {
            if let Some(value) = replace(stage, unit.ch) {
                next.extend(value.chars().map(|ch| Unit {
                    ch,
                    origin: unit.origin,
                }));
            } else {
                next.push(unit);
            }
        }
        units = next;
    }
    View {
        text: units.iter().map(|u| u.ch).collect(),
        units,
    }
}

#[derive(Clone, Copy)]
struct Term {
    text: &'static str,
    left: bool,
    right: bool,
}
#[derive(Clone, Copy)]
struct Segment {
    alternatives: &'static [Term],
    repeats: usize,
    negative: bool,
}
#[derive(Clone, Copy)]
struct Rule {
    process: Pt,
    id: u32,
    segments: &'static [Segment],
}

const fn t(text: &'static str) -> Term {
    Term {
        text,
        left: false,
        right: false,
    }
}
const fn lb(text: &'static str) -> Term {
    Term {
        text,
        left: true,
        right: false,
    }
}
const fn rb(text: &'static str) -> Term {
    Term {
        text,
        left: false,
        right: true,
    }
}
const fn seg(alternatives: &'static [Term], repeats: usize, negative: bool) -> Segment {
    Segment {
        alternatives,
        repeats,
        negative,
    }
}

const RULES: &[Rule] = &[
    Rule {
        process: Pt::DELETE,
        id: 1,
        segments: &[seg(&[t("ab")], 1, false)],
    },
    Rule {
        process: Pt::DELETE,
        id: 2,
        segments: &[seg(&[t("ab")], 1, false), seg(&[t("a-b")], 1, true)],
    },
    Rule {
        process: Pt::NORMALIZE,
        id: 3,
        segments: &[seg(&[t("a")], 2, false)],
    },
    Rule {
        process: Pt::from_bits_retain(0b0001_0010),
        id: 4,
        segments: &[seg(&[t("zhong")], 1, false), seg(&[t("guo")], 1, false)],
    },
    Rule {
        process: Pt::from_bits_retain(0b0101_0000),
        id: 5,
        segments: &[seg(&[t("zhong")], 1, false), seg(&[t("fire")], 1, false)],
    },
    Rule {
        process: Pt::EMOJI_NORM,
        id: 6,
        segments: &[
            seg(&[t("fire"), t("smiling_face_with_smiling_eyes")], 1, false),
            seg(&[t("face")], 1, false),
        ],
    },
    Rule {
        process: Pt::NONE,
        id: 7,
        segments: &[seg(&[lb("a"), rb("b")], 1, false), seg(&[t("中")], 1, true)],
    },
    Rule {
        process: Pt::from_bits_retain(0b0000_1100),
        id: 8,
        segments: &[seg(&[t("a")], 2, false)],
    },
    Rule {
        process: Pt::NONE,
        id: 1,
        segments: &[seg(&[t("b")], 1, false)],
    },
    Rule {
        process: Pt::ROMANIZE,
        id: 9,
        segments: &[seg(&[lb("zhong")], 1, false)],
    },
    Rule {
        process: Pt::EMOJI_NORM,
        id: 10,
        segments: &[seg(&[lb("fire")], 1, false)],
    },
];

fn expression(segments: &[Segment]) -> String {
    let mut out = String::new();
    for segment in segments {
        for _ in 0..segment.repeats {
            if !out.is_empty() {
                out.push(if segment.negative { '~' } else { '&' });
            }
            for (i, term) in segment.alternatives.iter().enumerate() {
                if i != 0 {
                    out.push('|');
                }
                if term.left {
                    out.push_str(r"\b");
                }
                out.push_str(term.text);
                if term.right {
                    out.push_str(r"\b");
                }
            }
        }
    }
    out
}

fn hits(view: &View, terms: &[Term]) -> BTreeSet<(usize, usize)> {
    let mut found = BTreeSet::new();
    for term in terms {
        for (start, _) in view.text.char_indices() {
            if !view.text[start..].starts_with(term.text) {
                continue;
            }
            let end = start + term.text.len();
            let left_ok = !term.left
                || start == 0
                || !word(view.text[..start].chars().next_back().unwrap())
                || !word(view.text[start..].chars().next().unwrap());
            let right_ok = !term.right
                || end == view.text.len()
                || !word(view.text[end..].chars().next().unwrap())
                || !word(view.text[..end].chars().next_back().unwrap());
            if left_ok && right_ok {
                found.insert((start, end));
            }
        }
    }
    found
}
fn word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || !ch.is_ascii()
}

fn expected(text: &str, rule: Rule) -> Option<(usize, usize)> {
    let mut views = vec![transformed(text, rule.process, false)];
    if rule.process.contains(Pt::DELETE) {
        views.push(transformed(text, rule.process, true));
    }
    let mut positives = Vec::new();
    for segment in rule.segments {
        if segment.negative {
            if views
                .iter()
                .any(|view| hits(view, segment.alternatives).len() >= segment.repeats)
            {
                return None;
            }
        } else {
            positives.push(segment);
        }
    }
    let per_view: Vec<Vec<Vec<(usize, usize)>>> = views
        .iter()
        .map(|view| {
            positives
                .iter()
                .map(|segment| {
                    hits(view, segment.alternatives)
                        .into_iter()
                        .map(|(s, e)| view.original_range(s, e))
                        .collect()
                })
                .collect()
        })
        .collect();
    let qualified: Vec<Vec<bool>> = per_view
        .iter()
        .map(|by_segment| {
            by_segment
                .iter()
                .zip(&positives)
                .map(|(hits, segment)| hits.len() >= segment.repeats)
                .collect()
        })
        .collect();
    if (0..positives.len()).any(|segment| !(0..views.len()).any(|view| qualified[view][segment])) {
        return None;
    }
    let all: Vec<_> = per_view.iter().flatten().flatten().copied().collect();
    let mut best = None;
    {
        let starts: BTreeSet<_> = all.iter().map(|r| r.0).collect();
        let ends: BTreeSet<_> = all.iter().map(|r| r.1).collect();
        for start in starts {
            for &end in ends.range(start..) {
                let enough = (0..positives.len()).all(|segment| {
                    (0..views.len()).any(|view| {
                        qualified[view][segment]
                            && per_view[view][segment]
                                .iter()
                                .filter(|&&(s, e)| s >= start && e <= end)
                                .count()
                                >= positives[segment].repeats
                    })
                });
                let anchored = (0..positives.len()).any(|segment| {
                    (0..views.len()).any(|view| {
                        qualified[view][segment]
                            && per_view[view][segment]
                                .iter()
                                .any(|&(s, e)| s == start && e <= end)
                            && per_view[view][segment]
                                .iter()
                                .filter(|&&(s, e)| s >= start && e <= end)
                                .count()
                                >= positives[segment].repeats
                    })
                });
                if enough && anchored {
                    let candidate = (start, end);
                    if best.is_none_or(|old| candidate < old) {
                        best = Some(candidate);
                    }
                }
            }
        }
    }
    best
}

fn check_text(matcher: &SimpleMatcher, rules: &[Rule], text: &str) {
    let expected: Vec<_> = rules
        .iter()
        .filter_map(|rule| {
            expected(text, *rule).map(|range| (range.0, range.1, rule.process, rule.id))
        })
        .collect();
    let mut actual: Vec<_> = matcher
        .process(text)
        .into_iter()
        .map(|hit| hit.word_id)
        .collect();
    actual.sort_unstable();
    let mut identities: Vec<_> = expected.iter().map(|hit| hit.3).collect();
    identities.sort_unstable();
    assert_eq!(actual, identities, "process {text:?}");
    assert_eq!(
        matcher.is_match(text),
        !expected.is_empty(),
        "is_match {text:?}"
    );
    match (matcher.find_match(text), expected.is_empty()) {
        (None, true) => {}
        (Some(found), false) => assert!(identities.contains(&found.word_id), "find_match {text:?}"),
        (None, false) => panic!("find_match missed {text:?}"),
        (Some(_), true) => panic!("find_match spuriously matched {text:?}"),
    }
    let first = expected
        .iter()
        .copied()
        .min()
        .map(|(start, end, _, id)| (start, end, id));
    assert_eq!(
        matcher
            .find_first_match(text)
            .map(|hit| (hit.start, hit.end, hit.result.word_id)),
        first,
        "first {text:?}"
    );
}

fn run(mut builder: matcher_rs::SimpleMatcherBuilder) {
    for rule in RULES {
        builder = builder.add_word(rule.process, rule.id, expression(rule.segments));
    }
    let matcher = builder.build().unwrap();
    const ALPHABET: [char; 11] = ['a', 'b', ' ', '-', 'Ａ', '！', '中', '國', '国', '🔥', '😊'];
    for len in 0..=4 {
        for mut code in 0..ALPHABET.len().pow(len) {
            let text: String = (0..len)
                .map(|_| {
                    let ch = ALPHABET[code % ALPHABET.len()];
                    code /= ALPHABET.len();
                    ch
                })
                .collect();
            check_text(&matcher, RULES, &text);
        }
    }
}

const PURE_RULES: &[Rule] = &[
    Rule {
        process: Pt::NONE,
        id: 20,
        segments: &[seg(&[t("a")], 1, false)],
    },
    Rule {
        process: Pt::NORMALIZE,
        id: 21,
        segments: &[seg(&[t("a")], 1, false)],
    },
    Rule {
        process: Pt::ROMANIZE,
        id: 22,
        segments: &[seg(&[t("zhong")], 1, false)],
    },
    Rule {
        process: Pt::EMOJI_NORM,
        id: 23,
        segments: &[seg(&[t("fire")], 1, false)],
    },
];

fn run_pure_literals(mut builder: matcher_rs::SimpleMatcherBuilder) {
    for rule in PURE_RULES {
        builder = builder.add_word(rule.process, rule.id, expression(rule.segments));
    }
    let matcher = builder.build().unwrap();
    for text in ["a", "Ａ", "中", "a中", "🔥", "x", "a🔥"] {
        check_text(&matcher, PURE_RULES, text);
    }
}

#[test]
fn production_matches_transformed_reference() {
    run(SimpleMatcher::builder());
    run_pure_literals(SimpleMatcher::builder());
}

#[test]
fn transformation_fixtures_match_reference() {
    let mut builder = SimpleMatcher::builder();
    for rule in RULES {
        builder = builder.add_word(rule.process, rule.id, expression(rule.segments));
    }
    let matcher = builder.build().unwrap();
    for text in [
        "中國", "😊", "🔥", "a-b", "Ａ！a", "a_b", " a ", "a中", "a🔥",
    ] {
        check_text(&matcher, RULES, text);
    }
}

#[test]
fn deletion_preserves_thresholds_and_source_intervals() {
    const CASES: &[Rule] = &[
        Rule {
            process: Pt::DELETE,
            id: 31,
            segments: &[seg(&[t("ab"), t("ba")], 2, false), seg(&[t("a")], 1, false)],
        },
        Rule {
            process: Pt::DELETE,
            id: 32,
            segments: &[seg(&[t("ab")], 1, false), seg(&[t("ba")], 2, true)],
        },
        Rule {
            process: Pt::DELETE,
            id: 33,
            segments: &[seg(&[t("a-b")], 2, false)],
        },
        Rule {
            process: Pt::DELETE,
            id: 34,
            segments: &[seg(&[lb("b")], 1, false), seg(&[t("ab")], 1, false)],
        },
    ];
    for rule in CASES {
        let m = SimpleMatcher::builder()
            .add_word(rule.process, rule.id, expression(rule.segments))
            .build()
            .unwrap();
        for text in [
            "",
            "aba",
            "ababa",
            "a-baba",
            "a-b a-b",
            "ab-a-b-a",
            "🙂a-b-a",
            "aa-b",
        ] {
            check_text(&m, std::slice::from_ref(rule), text);
        }
    }
}

#[test]
fn independent_literal_groups_compete_with_cross_view_proofs() {
    let mut builder = SimpleMatcher::builder()
        .add_word(Pt::NONE, 7, "bc|abc")
        .add_word(Pt::NONE, 3, "abc")
        .add_word(Pt::NORMALIZE, 3, "abc")
        .add_word(Pt::DELETE, 2, "a-b&ab~stop");
    for id in 10..22 {
        builder = builder.add_word(Pt::NORMALIZE, id, "abc");
    }
    let matcher = builder.build().unwrap();
    for (text, winner, count) in [
        ("abc", Some((3, "abc", 0, 3)), 15),
        ("ＡＢＣ", Some((3, "abc", 0, 9)), 13),
        ("a-b abc", Some((2, "a-b&ab~stop", 0, 3)), 16),
        ("a-b abc stop", Some((3, "abc", 4, 7)), 15),
        ("a-b stop", None, 0),
        ("no hit", None, 0),
    ] {
        let text = format!("{text}{}", " ".repeat(80));
        let results = matcher.process(&text);
        assert_eq!(results.len(), count);
        assert_eq!(matcher.is_match(&text), winner.is_some());
        let first = matcher.find_first_match(&text);
        assert_eq!(
            first
                .as_ref()
                .map(|h| (h.result.word_id, h.result.word.as_ref(), h.start, h.end)),
            winner
        );
        let mut output = results;
        matcher.process_into(&text, &mut output);
        assert_eq!(output.len(), 2 * count);
        let mut calls = 0;
        assert_eq!(
            matcher.for_each_match(&text, |_| {
                calls += 1;
                true
            }),
            winner.is_some()
        );
        assert_eq!(calls, usize::from(count > 0));
    }
}

#[test]
fn raw_literal_winner_precedes_an_independent_veto_group() {
    let matcher = SimpleMatcher::builder()
        .add_word(Pt::NONE, 8, "bc|abcdef")
        .add_word(Pt::NONE, 7, "abcdef")
        .add_word(Pt::NORMALIZE, 1, "abcdef~later")
        .build()
        .unwrap();
    for text in ["abcdef", "abcdef later", "🙂abcdef later"] {
        let found = matcher.find_first_match(text).unwrap();
        assert_eq!(found.result.word_id, 7);
        assert_eq!(&text[found.start..found.end], "abcdef");
        assert!(matcher.is_match(text));
        assert_eq!(
            matcher.process(text).len(),
            if text.ends_with("later") { 2 } else { 3 }
        );
    }
}
