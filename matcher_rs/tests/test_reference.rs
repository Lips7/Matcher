//! Exhaustive small-input model. The parser is not shared: fixtures start as
//! structured terms and are rendered into expressions for the public API.

use std::collections::BTreeSet;

use matcher_rs::{Matcher, Transform};

#[derive(Clone, Copy)]
struct Term {
    text: &'static str,
    left: bool,
    right: bool,
}

#[derive(Clone, Copy)]
struct Segment {
    terms: &'static [Term],
    repeats: usize,
    negative: bool,
}

const A: Term = Term {
    text: "a",
    left: false,
    right: false,
};
const AA: Term = Term {
    text: "aa",
    left: false,
    right: false,
};
const B: Term = Term {
    text: "b",
    left: false,
    right: false,
};
const HAN: Term = Term {
    text: "中",
    left: false,
    right: false,
};
const LEFT_A: Term = Term { left: true, ..A };
const RIGHT_A: Term = Term { right: true, ..A };

const fn positive(terms: &'static [Term], repeats: usize) -> Segment {
    Segment {
        terms,
        repeats,
        negative: false,
    }
}

const fn negative(terms: &'static [Term], repeats: usize) -> Segment {
    Segment {
        terms,
        repeats,
        negative: true,
    }
}

const RULES: &[&[Segment]] = &[
    &[positive(&[A], 2), positive(&[B], 1)],
    &[positive(&[AA], 2)],
    &[positive(&[A, AA], 2), negative(&[B], 2)],
    &[positive(&[LEFT_A, RIGHT_A], 1), positive(&[HAN], 1)],
    &[positive(&[A, A], 2), negative(&[HAN], 1)],
    &[positive(&[B], 1), positive(&[A], 1), negative(&[AA], 1)],
];

fn expression(rule: &[Segment]) -> String {
    let mut encoded = String::new();
    for segment in rule {
        {
            if !encoded.is_empty() {
                encoded.push(if segment.negative && segment.repeats == 1 {
                    '~'
                } else {
                    '&'
                });
            }
            for (i, term) in segment.terms.iter().enumerate() {
                if i != 0 {
                    encoded.push('|');
                }
                if term.left {
                    encoded.push_str(r"\b");
                }
                encoded.push_str(term.text);
                if term.right {
                    encoded.push_str(r"\b");
                }
            }
            if segment.negative && segment.repeats > 1 {
                encoded.push_str(&format!("{{0,{}}}", segment.repeats - 1));
            } else if segment.repeats > 1 {
                encoded.push_str(&format!("{{{},}}", segment.repeats));
            }
        }
    }
    encoded
}

fn occurrences(text: &str, terms: &[Term]) -> BTreeSet<(usize, usize)> {
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut result = BTreeSet::new();
    for term in terms {
        for (start, ch) in text.char_indices() {
            let suffix = &text[start..];
            if !suffix.starts_with(term.text) {
                continue;
            }
            let end = start + term.text.len();
            let left = text[..start]
                .chars()
                .next_back()
                .is_some_and(|prev| is_word(prev) && is_word(ch));
            let right = text[end..].chars().next().is_some_and(|next| {
                is_word(next) && term.text.chars().next_back().is_some_and(is_word)
            });
            if !(term.left && left || term.right && right) {
                result.insert((start, end));
            }
        }
    }
    result
}

fn earliest_reference(text: &str, rule: &[Segment]) -> Option<(usize, usize)> {
    let mut positive = Vec::new();
    for segment in rule {
        let hits = occurrences(text, segment.terms);
        if segment.negative {
            if hits.len() >= segment.repeats {
                return None;
            }
        } else if hits.len() < segment.repeats {
            return None;
        } else {
            positive.push((hits, segment.repeats));
        }
    }

    // Enumerate candidate proof covers. Each positive segment can choose a
    // sufficient subset inside the cover, independently of the other segments.
    let starts = positive
        .iter()
        .flat_map(|(hits, _)| hits.iter().map(|hit| hit.0))
        .collect::<BTreeSet<_>>();
    let ends = positive
        .iter()
        .flat_map(|(hits, _)| hits.iter().map(|hit| hit.1))
        .collect::<BTreeSet<_>>();
    for start in starts {
        for &end in ends.range(start..) {
            if positive.iter().all(|(hits, repeats)| {
                hits.iter()
                    .filter(|&(s, e)| *s >= start && *e <= end)
                    .count()
                    >= *repeats
            }) {
                return Some((start, end));
            }
        }
    }
    None
}

#[test]
fn production_matches_reference_for_every_small_text() {
    check_reference(Matcher::builder());
}

fn check_reference(mut builder: matcher_rs::MatcherBuilder) {
    for (id, rule) in RULES.iter().enumerate() {
        builder = builder.add_expression(id as u32, Transform::NONE, expression(rule));
    }
    let matcher = builder.build().unwrap();

    const ALPHABET: [char; 4] = ['a', 'b', ' ', '中'];
    for len in 0..=6 {
        for mut input in 0..ALPHABET.len().pow(len) {
            let text: String = (0..len)
                .map(|_| {
                    let ch = ALPHABET[input % ALPHABET.len()];
                    input /= ALPHABET.len();
                    ch
                })
                .collect();

            let expected: Vec<_> = RULES
                .iter()
                .enumerate()
                .filter_map(|(id, rule)| {
                    earliest_reference(&text, rule).map(|(start, end)| (start, end, id as u32))
                })
                .collect();
            let mut proofs: Vec<_> = matcher
                .find_all(&text)
                .iter()
                .map(|m| (m.start, m.end, m.id))
                .collect();
            proofs.sort_unstable_by_key(|hit| hit.2);
            assert_eq!(proofs, expected, "all positions {text:?}");
            let mut actual = matcher.match_ids(&text);
            actual.sort_unstable();
            assert_eq!(
                actual,
                expected.iter().map(|hit| hit.2).collect::<Vec<_>>(),
                "{text:?}"
            );
            assert_eq!(matcher.is_match(&text), !expected.is_empty(), "{text:?}");
            assert_eq!(
                matcher.find(&text).map(|hit| (hit.start, hit.end, hit.id)),
                expected.iter().copied().min(),
                "{text:?}",
            );
        }
    }
}
