//! Independent bounded oracle for transformed text. Mappings here are a small,
//! hand-authored sample; this deliberately does not read production tables.
use std::collections::BTreeSet;

use matcher_rs::{Matcher, Transform as Pt};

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
        (Pt::NORMALIZE, '㏠') => Some("1日"),
        (Pt::NORMALIZE, 'ﬃ') => Some("ffi"),
        (Pt::NORMALIZE, 'Ａ') => Some("a"),
        (Pt::NORMALIZE, '！') => Some("!"),
        (Pt::NORMALIZE, '，') => Some(","),
        (Pt::VARIANT, '國') => Some("国"),
        (Pt::DELETE, '-' | '!' | ' ' | ',' | '！' | '，' | '_' | '🔥' | '😊') => Some(""),
        (Pt::ROMANIZE, '中') => Some(" zhong "),
        (Pt::ROMANIZE, '国') => Some(" guo "),
        (Pt::ROMANIZE, '國') => Some(" guo "),
        (Pt::EMOJI, '🔥') => Some(" fire "),
        (Pt::EMOJI, '😊') => Some(" smiling_face_with_smiling_eyes "),
        _ => None,
    }
}

fn transformed(text: &str, transform: Pt, skip_delete: bool) -> View {
    let mut units: Vec<_> = text
        .char_indices()
        .map(|(start, ch)| Unit {
            ch,
            origin: (start, start + ch.len_utf8()),
        })
        .collect();
    if transform.contains(Pt::EMOJI) {
        units.retain(|u| !matches!(u.ch, '\u{200d}' | '\u{fe0f}'));
    }
    for stage in [
        Pt::DELETE,
        Pt::NORMALIZE,
        Pt::VARIANT,
        Pt::ROMANIZE,
        Pt::EMOJI,
    ] {
        if !transform.contains(stage) || (skip_delete && stage == Pt::DELETE) {
            continue;
        }
        let mut next = Vec::new();
        for (i, unit) in units.iter().cloned().enumerate() {
            if let Some(value) = replace(stage, unit.ch) {
                let padded = stage == Pt::ROMANIZE || stage == Pt::EMOJI;
                let mut value = value;
                if padded && next.last().is_some_and(|u: &Unit| u.ch == ' ') {
                    value = value.strip_prefix(' ').unwrap_or(value);
                }
                if padded && units.get(i + 1).is_some_and(|u| u.ch == ' ') {
                    value = value.strip_suffix(' ').unwrap_or(value);
                }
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
    // The reference keeps edge padding only on patterns to derive guards.
    if !skip_delete {
        let generated = |u: &Unit| u.ch == ' ' && &text[u.origin.0..u.origin.1] != " ";
        if units.last().is_some_and(generated) {
            units.pop();
        }
        if units.first().is_some_and(generated) {
            units.remove(0);
        }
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
    transform: Pt,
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
        transform: Pt::DELETE,
        id: 1,
        segments: &[seg(&[t("ab")], 1, false)],
    },
    Rule {
        transform: Pt::DELETE,
        id: 2,
        segments: &[seg(&[t("ab")], 1, false), seg(&[t("a-b")], 1, true)],
    },
    Rule {
        transform: Pt::NORMALIZE,
        id: 3,
        segments: &[seg(&[t("a")], 2, false)],
    },
    Rule {
        transform: Pt::VARIANT.union(Pt::ROMANIZE),
        id: 4,
        segments: &[seg(&[t("zhong")], 1, false), seg(&[t("guo")], 1, false)],
    },
    Rule {
        transform: Pt::ROMANIZE.union(Pt::EMOJI),
        id: 5,
        segments: &[seg(&[t("zhong")], 1, false), seg(&[t("fire")], 1, false)],
    },
    Rule {
        transform: Pt::EMOJI,
        id: 6,
        segments: &[
            seg(&[t("fire"), t("smiling_face_with_smiling_eyes")], 1, false),
            seg(&[t("face")], 1, false),
        ],
    },
    Rule {
        transform: Pt::NONE,
        id: 7,
        segments: &[seg(&[lb("a"), rb("b")], 1, false), seg(&[t("中")], 1, true)],
    },
    Rule {
        transform: Pt::DELETE.union(Pt::NORMALIZE),
        id: 8,
        segments: &[seg(&[t("a")], 2, false)],
    },
    Rule {
        transform: Pt::NONE,
        id: 11,
        segments: &[seg(&[t("b")], 1, false)],
    },
    Rule {
        transform: Pt::ROMANIZE,
        id: 9,
        segments: &[seg(&[lb("zhong")], 1, false)],
    },
    Rule {
        transform: Pt::EMOJI,
        id: 10,
        segments: &[seg(&[lb("fire")], 1, false)],
    },
];

fn expression(segments: &[Segment]) -> String {
    let mut out = String::new();
    for segment in segments {
        {
            if !out.is_empty() {
                out.push(if segment.negative && segment.repeats == 1 {
                    '~'
                } else {
                    '&'
                });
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
            if segment.negative && segment.repeats > 1 {
                out.push_str(&format!("{{0,{}}}", segment.repeats - 1));
            } else if segment.repeats > 1 {
                out.push_str(&format!("{{{},}}", segment.repeats));
            }
        }
    }
    out
}

fn hits(view: &View, terms: &[Term], transform: Pt) -> BTreeSet<(usize, usize)> {
    let mut found = BTreeSet::new();
    for term in terms {
        let mapped = transformed(term.text, transform, true);
        let generated_space =
            |unit: &Unit| unit.ch == ' ' && &term.text[unit.origin.0..unit.origin.1] != " ";
        let left_guard = term.left || mapped.units.first().is_some_and(generated_space);
        let right_guard = term.right || mapped.units.last().is_some_and(generated_space);
        let left = usize::from(mapped.units.first().is_some_and(generated_space));
        let right = usize::from(mapped.units.last().is_some_and(generated_space));
        let start_byte = mapped
            .text
            .chars()
            .take(left)
            .map(char::len_utf8)
            .sum::<usize>();
        let end_byte = mapped.text.len()
            - mapped
                .text
                .chars()
                .rev()
                .take(right)
                .map(char::len_utf8)
                .sum::<usize>();
        let literal = &mapped.text[start_byte..end_byte];
        if literal.is_empty() {
            continue;
        }
        for (start, _) in view.text.char_indices() {
            if !view.text[start..].starts_with(literal) {
                continue;
            }
            let end = start + literal.len();
            let left_ok = !left_guard
                || start == 0
                || !word(view.text[..start].chars().next_back().unwrap())
                || !word(view.text[start..].chars().next().unwrap());
            let right_ok = !right_guard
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
    ch.is_alphanumeric() || ch == '_'
}

fn expected(text: &str, rule: Rule) -> Option<(usize, usize)> {
    let mut views = vec![transformed(text, rule.transform, false)];
    if rule.transform.contains(Pt::DELETE) {
        views.push(transformed(text, rule.transform, true));
    }
    let mut positives = Vec::new();
    for segment in rule.segments {
        if segment.negative {
            if views.iter().any(|view| {
                hits(view, segment.alternatives, rule.transform).len() >= segment.repeats
            }) {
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
                    hits(view, segment.alternatives, rule.transform)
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

fn check_text(matcher: &Matcher, rules: &[Rule], text: &str) {
    let expected: Vec<_> = rules
        .iter()
        .filter_map(|rule| {
            expected(text, *rule).map(|range| (range.0, range.1, rule.transform, rule.id))
        })
        .collect();
    let mut actual: Vec<_> = matcher.match_ids(text);
    actual.sort_unstable();
    let mut identities: Vec<_> = expected.iter().map(|hit| hit.3).collect();
    identities.sort_unstable();
    assert_eq!(actual, identities, "transform {text:?}");
    assert_eq!(
        matcher.is_match(text),
        !expected.is_empty(),
        "is_match {text:?}"
    );
    match (matcher.find_any(text), expected.is_empty()) {
        (None, true) => {}
        (Some(found), false) => assert!(identities.contains(&found), "find_any {text:?}"),
        (None, false) => panic!("find_any missed {text:?}"),
        (Some(_), true) => panic!("find_any spuriously matched {text:?}"),
    }
    let mut proofs: Vec<_> = matcher
        .find_all(text)
        .iter()
        .map(|m| (m.start, m.end, m.id))
        .collect();
    let mut oracle: Vec<_> = expected
        .iter()
        .map(|&(start, end, _, id)| (start, end, id))
        .collect();
    proofs.sort_unstable();
    oracle.sort_unstable();
    assert_eq!(proofs, oracle, "find_all {text:?}");
    let first = expected
        .iter()
        .copied()
        .map(|(start, end, _, id)| (start, end, id))
        .min();
    assert_eq!(
        matcher.find(text).map(|hit| (hit.start, hit.end, hit.id)),
        first,
        "first {text:?}"
    );
}

fn run(mut builder: matcher_rs::MatcherBuilder) {
    for rule in RULES {
        builder = builder.add_expression(rule.id, rule.transform, expression(rule.segments));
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
        transform: Pt::NONE,
        id: 20,
        segments: &[seg(&[t("a")], 1, false)],
    },
    Rule {
        transform: Pt::NORMALIZE,
        id: 21,
        segments: &[seg(&[t("a")], 1, false)],
    },
    Rule {
        transform: Pt::ROMANIZE,
        id: 22,
        segments: &[seg(&[t("zhong")], 1, false)],
    },
    Rule {
        transform: Pt::EMOJI,
        id: 23,
        segments: &[seg(&[t("fire")], 1, false)],
    },
];

fn run_pure_literals(mut builder: matcher_rs::MatcherBuilder) {
    for rule in PURE_RULES {
        builder = builder.add_expression(rule.id, rule.transform, expression(rule.segments));
    }
    let matcher = builder.build().unwrap();
    for text in ["a", "Ａ", "中", "a中", "🔥", "x", "a🔥"] {
        check_text(&matcher, PURE_RULES, text);
    }
}

#[test]
fn production_matches_transformed_reference() {
    run(Matcher::builder());
    run_pure_literals(Matcher::builder());
}

#[test]
fn transformation_fixtures_match_reference() {
    let mut builder = Matcher::builder();
    for rule in RULES {
        builder = builder.add_expression(rule.id, rule.transform, expression(rule.segments));
    }
    let matcher = builder.build().unwrap();
    for text in [
        "中國", "😊", "🔥", "a-b", "Ａ！a", "a_b", " a ", "a中", "a🔥",
    ] {
        check_text(&matcher, RULES, text);
    }
}

#[test]
fn generated_edges_and_typed_spaces_match_reference() {
    const CASES: &[Rule] = &[
        Rule {
            transform: Pt::ROMANIZE.union(Pt::EMOJI),
            id: 39,
            segments: &[seg(&[t("中\u{fe0f}国")], 1, false)],
        },
        Rule {
            transform: Pt::ROMANIZE,
            id: 40,
            segments: &[seg(&[t("中")], 1, false)],
        },
        Rule {
            transform: Pt::EMOJI,
            id: 41,
            segments: &[seg(&[t("🔥")], 1, false)],
        },
        Rule {
            transform: Pt::ROMANIZE,
            id: 42,
            segments: &[seg(&[t("zhong")], 1, false)],
        },
    ];
    let mut builder = Matcher::builder();
    for rule in CASES {
        builder = builder.add_expression(rule.id, rule.transform, expression(rule.segments));
    }
    let matcher = builder.build().unwrap();
    for text in [
        "中国",
        "中\u{200d}国",
        "中\u{fe0f}国",
        "zhong guo",
        "中",
        "中中",
        "x中y",
        " 中 ",
        "  中  ",
        "zhong",
        "azhongb",
        "🔥",
        "x🔥y",
        " 🔥 ",
        "🔥🔥",
    ] {
        check_text(&matcher, CASES, text);
    }
}

#[test]
fn deletion_preserves_thresholds_and_source_intervals() {
    const CASES: &[Rule] = &[
        Rule {
            transform: Pt::DELETE,
            id: 31,
            segments: &[seg(&[t("ab"), t("ba")], 2, false), seg(&[t("a")], 1, false)],
        },
        Rule {
            transform: Pt::DELETE,
            id: 32,
            segments: &[seg(&[t("ab")], 1, false), seg(&[t("ba")], 2, true)],
        },
        Rule {
            transform: Pt::DELETE,
            id: 33,
            segments: &[seg(&[t("a-b")], 2, false)],
        },
        Rule {
            transform: Pt::DELETE,
            id: 34,
            segments: &[seg(&[lb("b")], 1, false), seg(&[t("ab")], 1, false)],
        },
    ];
    for rule in CASES {
        let m = Matcher::builder()
            .add_expression(rule.id, rule.transform, expression(rule.segments))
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
    let mut builder = Matcher::builder()
        .add_expression(7, Pt::NONE, "bc|abc")
        .add_expression(3, Pt::NONE, "abc")
        .add_expression(4, Pt::NORMALIZE, "abc")
        .add_expression(2, Pt::DELETE, "a-b&ab~stop");
    for id in 10..22 {
        builder = builder.add_expression(id, Pt::NORMALIZE, "abc");
    }
    let matcher = builder.build().unwrap();
    for (text, winner, count) in [
        ("abc", Some((3, "abc", 0, 3)), 15),
        ("ＡＢＣ", Some((4, "abc", 0, 9)), 13),
        ("a-b abc", Some((2, "a-b&ab~stop", 0, 3)), 16),
        ("a-b abc stop", Some((3, "abc", 4, 7)), 15),
        ("a-b stop", None, 0),
        ("no hit", None, 0),
    ] {
        let text = format!("{text}{}", " ".repeat(80));
        let results = matcher.match_ids(&text);
        assert_eq!(results.len(), count);
        assert_eq!(matcher.is_match(&text), winner.is_some());
        let first = matcher.find(&text);
        assert_eq!(
            first
                .as_ref()
                .map(|h| (h.id, matcher.rule(h.id).unwrap().text, h.start, h.end)),
            winner
        );
        let mut output = results;
        matcher.match_ids_into(&text, &mut output);
        assert_eq!(output.len(), count);
        assert_eq!(matcher.find_all(&text).len(), count);
    }
}

#[test]
fn raw_literal_winner_precedes_an_independent_veto_group() {
    let matcher = Matcher::builder()
        .add_expression(8, Pt::NONE, "bc|abcdef")
        .add_expression(7, Pt::NONE, "abcdef")
        .add_expression(1, Pt::NORMALIZE, "abcdef~later")
        .build()
        .unwrap();
    for text in ["abcdef", "abcdef later", "🙂abcdef later"] {
        let found = matcher.find(text).unwrap();
        assert_eq!(found.id, if text.ends_with("later") { 7 } else { 1 });
        assert_eq!(&text[found.start..found.end], "abcdef");
        assert!(matcher.is_match(text));
        assert_eq!(
            matcher.match_ids(text).len(),
            if text.ends_with("later") { 2 } else { 3 }
        );
    }
}

// Compile identical positive and negative conditions in distinct scopes.
// The oracle enumerates transformed occurrences independently of the
// compiler's fact ownership, nomination and early-exit decisions.
fn check_shared_scopes(documents: usize) {
    const COMMON: &[&[Segment]] = &[
        &[seg(&[t("ab")], 1, false)],
        &[seg(&[t("a")], 1, false)],
        &[seg(&[t("b"), t("国")], 1, false)],
        &[seg(&[t("国")], 1, false)],
        &[seg(&[t("ab")], 1, false), seg(&[t("国")], 1, true)],
        &[seg(&[t("a")], 1, false), seg(&[t("b"), t("国")], 1, false)],
        &[seg(&[t("b")], 1, false), seg(&[t("ab")], 1, true)],
        &[seg(&[t("ab")], 1, false)],
    ];
    const COUNTED: &[&[Segment]] = &[
        &[seg(&[t("a")], 2, false), seg(&[t("国")], 1, false)],
        &[seg(&[t("a")], 2, false), seg(&[t("b")], 1, true)],
        &[seg(&[t("国")], 1, false), seg(&[t("a")], 2, true)],
        &[seg(&[lb("ab"), rb("国")], 1, false)],
    ];
    let n = Pt::NORMALIZE;
    let d = Pt::DELETE;
    let v = Pt::VARIANT;
    let scopes = [
        (n, n),
        (n | d, n | d),
        (v | n, v | n),
        (n, n | d),
        (n | d, n),
        (n | d, v | n),
        (v | n | d, v | n),
        (n, v | n | d),
        (Pt::NONE, n),
        (d, n | d),
        (Pt::NONE, Pt::NONE),
        (v | n | d, v | n | d),
        (v, d),
    ];
    let alphabet = [
        'a', 'b', '国', '國', 'Ａ', '!', '-', ' ', '中', '🔥', 'a', 'b',
    ];
    let mut seed = 0x7cd9_e28b_8453_d274_u64;
    let docs: Vec<String> = (0..documents)
        .map(|n| {
            (0..n % 14)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    alphabet[seed as usize % alphabet.len()]
                })
                .collect()
        })
        .collect();
    for (even, odd) in scopes {
        for extra in [&[][..], COUNTED] {
            let mut builder = Matcher::builder();
            let mut rules = Vec::new();
            for (i, &segments) in COMMON.iter().chain(extra).enumerate() {
                let transform = if i % 2 == 0 { even } else { odd };
                let id = 1000 - i as u32 * 13;
                builder = builder.add_expression(id, transform, expression(segments));
                rules.push(Rule {
                    transform,
                    id,
                    segments,
                });
            }
            let matcher = builder.build().unwrap();
            for doc in &docs {
                check_text(&matcher, &rules, doc);
            }
        }
    }
}

#[test]
fn shared_conditions_use_their_own_scope_and_polarity() {
    check_shared_scopes(48);
}

#[test]
#[ignore = "extended differential run: 205738 cases across five query contracts"]
fn shared_conditions_extended() {
    check_shared_scopes(7913);
}

#[test]
fn shared_alternatives_rank_original_intervals() {
    const CASES: &[Rule] = &[
        Rule {
            transform: Pt::NORMALIZE,
            id: 2,
            segments: &[seg(&[t("a中1日"), t("中")], 1, false)],
        },
        Rule {
            transform: Pt::NORMALIZE,
            id: 9,
            segments: &[seg(&[t("中"), t("i"), t("ffia")], 1, false)],
        },
        Rule {
            transform: Pt::NORMALIZE,
            id: 41,
            segments: &[seg(&[t("a"), t("日a"), t("i")], 1, false)],
        },
    ];
    const SETTLED: &[Rule] = &[
        Rule {
            transform: Pt::NORMALIZE,
            id: 2,
            segments: &[seg(&[t("a"), t("a中")], 1, false)],
        },
        Rule {
            transform: Pt::NORMALIZE,
            id: 9,
            segments: &[seg(&[t("i"), t("ffi")], 1, false)],
        },
        Rule {
            transform: Pt::NORMALIZE,
            id: 41,
            segments: &[seg(&[t("日"), t("1日"), t("ffi")], 1, false)],
        },
    ];
    for cases in [CASES, SETTLED] {
        let mut b = Matcher::builder();
        for rule in cases {
            b = b.add_expression(rule.id, rule.transform, expression(rule.segments));
        }
        let matcher = b.build().unwrap();
        const PARTS: [&str; 8] = ["", "a", "Ａ", "中", "㏠", "ﬃ", "ffia", "日a"];
        for a in PARTS {
            for b in PARTS {
                for c in PARTS {
                    check_text(&matcher, cases, &format!("{a}{b}{c}"));
                }
            }
        }
    }
}
