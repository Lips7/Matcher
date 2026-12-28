use crate::{
    Matcher,
    RuleKind::Expression,
    Transform as P,
    syntax::{Parser, Segment, boundary},
};
type R = (usize, usize);
fn parse(
    kind: crate::RuleKind,
    expression: &str,
    pipeline: P,
) -> Result<Vec<Segment<'_>>, crate::syntax::RuleError> {
    let mut segments = Vec::new();
    Parser::default().parse(kind, expression, pipeline, &mut segments)?;
    Ok(segments)
}
fn oracle(t: P, parsed: &[Segment<'_>], text: &str) -> Option<R> {
    let other = t.literal_pipeline();
    let mut views = vec![t.projected(text)];
    if t != other {
        views.push(other.projected(text));
    }
    let mut start = (usize::MAX, usize::MAX);
    let mut finish = 0;
    for seg in parsed {
        let mut best = None;
        let mut min = usize::MAX;
        for v in &views {
            let mut ends = vec![];
            let mut first = (usize::MAX, usize::MAX);
            for a in &*seg.alternatives {
                let needle = &*a.literal;
                let text = v.text.as_bytes();
                for pos in memchr::memchr_iter(needle.as_bytes()[0], text) {
                    if text[pos..].starts_with(needle.as_bytes()) {
                        let range = pos..pos + needle.len();
                        if a.guard & boundary::class(&v.text, &range) == 0 {
                            continue;
                        }
                        let origin = v.original(range);
                        ends.push(origin.end);
                        first = first.min((origin.start, origin.end));
                    }
                }
            }
            if ends.len() >= seg.threshold as usize {
                if seg.negative {
                    return None;
                }
                ends.sort_unstable();
                let end = ends[seg.threshold as usize - 1];
                let bound = (first.0, first.1.max(end));
                best = Some(best.map_or(bound, |r: R| r.min(bound)));
                min = min.min(end);
            }
        }
        if !seg.negative {
            start = start.min(best?);
            finish = finish.max(min);
        }
    }
    Some((start.0, finish.max(start.1)))
}
struct Rng(u64);
impl Rng {
    fn rand(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % n
    }
    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.rand(choices.len())]
    }
}
#[test]
fn rreview() {
    let all = [
        "a", "b", "c", "s", "ss", "ab", "ba", "abc", "ba", "a-", "-a", " ", "be", "bee", "e", "dd",
        "tm", "tmab", "zhong", "中", "国", "國", "车", "車", "停车", "一", "1", "西", "a火", "火",
        "🔥", "fire", "a b", "ff", "aa", "aa", "aaa", "see", "egg", "℡", "á", "è", "æ", "π", "ρ",
    ];
    let non = [
        "国", "车", "停", "车", "停车", "一", "中", "中中", "中国", "見", "见", "火", "锅", "火锅",
        "φ", "π", "ρ", "ß", "Ω",
    ];
    let join = [
        "a", "b", "c", "s", "ss", "ab", "ba", "abc", "ba", "a", "be", "e", "tm", "tmab", "zhong",
        "中", "国", "國", "车", "車", "停车", "一", "1", "西", "a火", "火", "fire", "ff", "aa",
        "aaa", "ee", "á", "è", "æ", "π", "ρ",
    ];
    let chars = [
        "a", "a", "a", "b", "b", "c", "aa", "ab", "d", "e", "b", "a", "x", "A", "Ｃ", "Ａ", "Ｂ",
        "ß", "à", "á", "℡", "™", "ﬀ", "--", "-", "-", ",", "!", "_", " ", "  ", "中", "一", "１",
        "中国", "國", "国", "车", "⾞", "停", "车", "火", "🔥", "🔥", "🔥", "️", "👨", "℡", "⾒",
        "見", "见", "⒈", "℀", "🎉", "🪅", "﹣", "1", "́", "Ⅎ",
    ];
    let masks = [
        0u16, 2, 4, 6, 1, 3, 5, 7, 8, 10, 12, 14, 16, 18, 20, 22, 32, 34, 36, 38, 39, 64, 66, 68,
        70, 72, 128, 130, 132, 134, 256, 258, 260, 262, 268, 320, 322, 324, 326, 332, 334, 390,
    ];
    let mut rng = Rng(std::env::var("SEED")
        .unwrap_or("2078953841".into())
        .parse()
        .unwrap());
    let n = std::env::var("NUM")
        .unwrap_or("4000".into())
        .parse::<usize>()
        .unwrap();
    for i in 0..n {
        let mut builder = Matcher::builder();
        let mut rules = vec![];
        let count = rng.pick(&[1, 1, 2, 2, 3, 4, 5, 8, 10, 16, 30, 70]);
        let strategy = rng.rand(10);
        let prefer = rng.pick(&masks);
        let direct = rng.rand(4);
        let words: &[&str] = match strategy {
            1 | 4 | 7 => &join,
            2 | 9 => &non,
            _ => &all,
        };
        for r in 0..count {
            let (t, expr) = loop {
                let mask = match strategy {
                    0 | 2 | 3 => prefer,
                    1 => rng.pick(&[4, 6]),
                    4 => rng.pick(&[4, 6, 7, 5, 12, 14]),
                    5 => rng.pick(&[0, 2]),
                    6 => rng.pick(&[0, 1, 2, 3, 4, 5, 6, 7]),
                    7 => rng.pick(&[4, 6, 6, 6, 6, 6]),
                    _ => rng.pick(&masks),
                };
                let t = P::checked(mask).unwrap();
                let word = rng.pick(words);
                let term = if r > 0 && rng.rand(5) == 0 {
                    let (_, e): &(P, String) = rng.pick(&rules.iter().collect::<Vec<_>>());
                    e.clone()
                } else {
                    let mut lhs = word.to_owned();
                    if rng.rand(8) == 0 {
                        lhs.push('|');
                        lhs.push_str(rng.pick(words));
                    }
                    let style = if direct == 0 || direct == 1 && r > 0 {
                        0
                    } else if strategy == 1 || strategy == 4 || strategy == 7 {
                        rng.rand(5)
                    } else {
                        rng.rand(14)
                    };
                    let second = rng.pick(words);
                    match style {
                        0 | 1 => lhs,
                        2 => format!("{lhs}~{second}"),
                        3 => format!("{lhs}&{second}"),
                        4 => format!("{lhs}&{second}~{}", rng.pick(words)),
                        5 => format!(r"\b{lhs}"),
                        6 => format!(r"{lhs}\b"),
                        7 => format!(r"\b{lhs}\b"),
                        8 => format!("{lhs}{{2,}}"),
                        9 => format!("{lhs}{{1}}"),
                        10 => format!("{lhs}{{2}}&{second}"),
                        11 => format!("{lhs}{{2,}}~{second}"),
                        12 => format!("{lhs}&{second}{{0,1}}"),
                        _ => format!("{lhs}|{second}{{2,3}}"),
                    }
                };
                if parse(Expression, &term, t.literal_pipeline()).is_ok() {
                    break (t, term);
                }
            };
            builder = builder.add_expression(r as u32, t, expr.clone());
            rules.push((t, expr));
        }
        let matcher = builder.build().unwrap();
        let parsed = rules
            .iter()
            .map(|(t, e)| parse(Expression, e, t.literal_pipeline()).unwrap())
            .collect::<Vec<_>>();
        for j in 0..28 {
            let mut text = String::new();
            let alpha = if j < 9 {
                &chars[..15]
            } else if j < 16 {
                &chars[..32]
            } else {
                &chars[..]
            };
            let len = if j == 0 || j == 9 || j == 16 {
                0
            } else {
                rng.rand(15)
            };
            for _ in 0..len {
                text.push_str(rng.pick(alpha));
            }
            if j % 7 == 0 {
                let seg = &rng.pick(&parsed.iter().collect::<Vec<_>>())[0];
                let lit = &seg.alternatives[0].literal;
                text.push_str(lit);
            }
            if j % 4 == 0 {
                let target = rng.pick(&[63, 64, 65, 127, 128, 129, 383, 384, 385]);
                let insert = text.floor_char_boundary(rng.rand(text.len().max(1)));
                text.insert_str(insert, &rng.pick(&[".", "-", "q", "ab"]).repeat(target));
            }
            if j == 27 && i % 10 == 0 {
                text.push_str(&"-".repeat(4100));
                text.push_str(rng.pick(words));
            }
            let mut expected = rules
                .iter()
                .enumerate()
                .filter_map(|(r, (t, _))| {
                    oracle(*t, &parsed[r], &text).map(|(s, e)| (s, e, r as u32))
                })
                .collect::<Vec<_>>();
            expected.sort_unstable();
            let mut ids = expected.iter().map(|t| t.2).collect::<Vec<_>>();
            ids.sort_unstable();
            let mut actual = matcher
                .find_all(&text)
                .into_iter()
                .map(|hit| (hit.start, hit.end, hit.id))
                .collect::<Vec<_>>();
            actual.sort_unstable();
            let mut got = matcher.match_ids(&text);
            got.sort_unstable();
            let first = matcher.find(&text).map(|h| (h.start, h.end, h.id));
            let witness = matcher.find_any(&text);
            let yes = matcher.is_match(&text);
            if actual != expected
                || got != ids
                || first != expected.first().copied()
                || yes != !ids.is_empty()
                || !witness.map_or(ids.is_empty(), |w| ids.contains(&w))
            {
                panic!(
                    "case {i}/{j} {rules:?} on {text:?} expected {expected:?} actual {actual:?} got {got:?} first {first:?} any {witness:?} yes {yes:?}"
                );
            }
        }
    }
}
