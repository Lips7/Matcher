//! Find the earliest literal by start, then end, without scanning past the
//! winner.

use std::ops::ControlFlow;

use aho_corasick::{Input, automaton::OverlappingState};

use super::{Backend, Index};

// Byte start, byte end, and indexed pattern ID.
type Hit = (usize, usize, usize);

impl Index {
    /// A hit at the first matching end can lose only to a containing
    /// literal that starts earlier. Inside that literal it must also be
    /// among the earliest-ending hits. Include all ties, regardless of
    /// automaton output order. At most one hit per start shares that end.
    pub(crate) fn prepare_first(&mut self, literals: &[&str]) {
        if !matches!(self, Self::Charwise(_) | Self::Bytewise(_)) || self.equal_width_automaton() {
            return;
        }
        let mut covered = vec![0u64; literals.len().div_ceil(64)];
        for word in literals {
            let mut end = None;
            let _: ControlFlow<()> = self.occurrences(word, |id, span| {
                if *end.get_or_insert(span.end) != span.end {
                    return ControlFlow::Break(());
                }
                if span.start > 0 {
                    covered[id / 64] |= 1 << (id % 64);
                }
                ControlFlow::Continue(())
            });
        }
        match self {
            Self::Charwise(index) => index.covered = covered.into_boxed_slice(),
            Self::Bytewise(index) => index.covered = covered.into_boxed_slice(),
            _ => unreachable!(),
        }
    }

    #[inline]
    fn first_is_final(&self, id: usize) -> bool {
        let covered = match self {
            Self::Charwise(index) => &index.covered,
            Self::Bytewise(index) => &index.covered,
            _ => return false,
        };
        covered
            .get(id / 64)
            .is_some_and(|word| word & (1 << (id % 64)) == 0)
    }

    #[inline]
    pub(crate) fn earliest_pattern(&self, text: &str) -> Option<Hit> {
        match self {
            Self::Automaton {
                index,
                start,
                equal_width,
                max_len,
            } => {
                let offset = start.offset(text)?;
                let input = Input::new(text).range(offset..);
                if *equal_width {
                    // Equal-width raw literals have the same ordering by end
                    // and start.
                    index
                        .find(input)
                        .map(|hit| (hit.start(), hit.end(), hit.pattern().as_usize()))
                } else {
                    earliest_automaton(index, input, *max_len)
                }
            }
            Self::Charwise(index)
                if !index.equal_width()
                    && text.len() >= 128
                    && index.max_pattern_len() <= 128
                    && text.len() >= index.max_pattern_len().saturating_mul(4) =>
            {
                let (span, id) = index
                    .occurrences(text, |id, span| ControlFlow::Break((span, id)))
                    .break_value()?;
                if self.first_is_final(id) {
                    return Some((span.start, span.end, id));
                }
                Some(refine_first(self, text, span, id))
            }
            _ => earliest_scan(self, text),
        }
    }
}

fn earliest_automaton(index: &Backend, mut input: Input<'_>, max_len: usize) -> Option<Hit> {
    let mut state = OverlappingState::start();
    let mut best: Option<Hit> = None;
    loop {
        index.find_overlapping(input.clone(), &mut state);
        let Some(hit) = state.get_match() else { break };
        let candidate = (hit.start(), hit.end(), hit.pattern().as_usize());
        if best.is_none_or(|(start, end, _)| (candidate.0, candidate.1) < (start, end)) {
            best = Some(candidate);
        }
        let start = best?.0;
        if start == 0 || hit.end() >= start.saturating_add(max_len) {
            break;
        }
        // A better start must be at most start - 1, so its end is bounded.
        input.set_end(input.end().min(start.saturating_add(max_len - 1)));
    }
    best
}

fn refine_first(index: &Index, text: &str, span: std::ops::Range<usize>, id: usize) -> Hit {
    let max_len = index.max_pattern_len();
    let mut best = (span.start, span.end, id);
    if span.start == 0 || span.len() == max_len {
        return best;
    }
    // Later hits end at or after span.end and are at most max_len bytes.
    // A better hit starts before span.start, so it ends by span.start + max_len
    // - 1.
    let from = text.floor_char_boundary(span.end.saturating_sub(max_len));
    let to = text.floor_char_boundary(text.len().min(span.start.saturating_add(max_len - 1)));
    let _: ControlFlow<()> = index.occurrences(&text[from..to], |id, span| {
        let candidate = (from + span.start, from + span.end, id);
        if (candidate.0, candidate.1) < (best.0, best.1) {
            best = candidate;
        }
        ControlFlow::Continue(())
    });
    best
}

fn earliest_scan(index: &Index, text: &str) -> Option<Hit> {
    let max_len = index.max_pattern_len();
    let equal_width = index.equal_width_automaton();
    let mut best: Option<Hit> = None;
    let visit = |best: &mut Option<Hit>, id, span: std::ops::Range<usize>| {
        let end = span.end;
        if best.is_none() && index.first_is_final(id) {
            *best = Some((span.start, end, id));
            return ControlFlow::Break(());
        }
        if best.is_none_or(|(start, end, _)| (span.start, span.end) < (start, end)) {
            *best = Some((span.start, span.end, id));
        }
        if equal_width
            || best.is_some_and(|(start, _, _)| start == 0 || end >= start.saturating_add(max_len))
        {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    // Long bytewise scans avoid the slice prefilter on mixed-script misses.
    if let Index::Bytewise(bytes) = index
        && text.len() >= 128
    {
        for hit in bytes.index.find_overlapping_iter_from_iter(text.bytes()) {
            let span = hit.start()..hit.end();
            let id = hit.value() as usize;
            // A late first hit suggests sparse matches. Bound the remaining
            // search instead of waiting for the iterator to find another hit.
            if best.is_none()
                && span.start >= 128
                && max_len <= 128
                && text.len() - span.end > 128
                && !index.first_is_final(id)
            {
                return Some(refine_first(index, text, span, id));
            }
            if visit(&mut best, id, span).is_break() {
                break;
            }
        }
    } else {
        let _ = index.occurrences(text, |id, span| visit(&mut best, id, span));
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_end_proof_includes_nested_and_tied_hits() {
        use super::super::{Bytewise, Charwise};

        let words = [
            "b",
            "abcd",
            "abcde",
            "bc",
            "界",
            "甲界乙",
            "共",
            "甲共",
            "aba",
            "aabaxa",
            "aa",
        ];
        for mut index in [
            Index::Bytewise(Bytewise::build(&words).unwrap()),
            Index::Charwise(Charwise::build(&words, None).unwrap()),
        ] {
            index.prepare_first(&words);
            for id in [0, 4, 6] {
                assert!(!index.first_is_final(id));
            }
            assert!(index.first_is_final(1));
            for left in [
                "",
                "中",
                "ab",
                "a",
                "甲",
                "甲界",
                "aa",
                "🙂".repeat(40).as_str(),
            ] {
                for right in words.into_iter().chain(["", "cde", "乙", "baxa"]) {
                    for tail in ["", "末".repeat(50).as_str()] {
                        let text = format!("{left}{right}{tail}");
                        let expected = words
                            .iter()
                            .enumerate()
                            .filter_map(|(id, word)| {
                                text.find(word).map(|start| (start, start + word.len(), id))
                            })
                            .min();
                        assert_eq!(index.earliest_pattern(&text), expected, "{text:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn automaton_widths_and_earliest_hits_match_reference() {
        let cases: &[(&[&str], bool)] = &[
            (&["ab", "bc", "é"], true),
            (&["abcdef", "bc", "xy", "xyz", "é中", "中"], false),
        ];
        for &(words, equal_width) in cases {
            let index = Index::build(words, false).unwrap();
            assert!(matches!(index, Index::Automaton { .. }));
            assert_eq!(index.equal_width_automaton(), equal_width);
            assert_eq!(
                index.max_pattern_len(),
                words.iter().map(|s| s.len()).max().unwrap()
            );
            for text in ["", "abc", "🙂xxabcdef", "xyz", "🙂é中xyz", "不存在"] {
                let expected = words
                    .iter()
                    .enumerate()
                    .filter_map(|(id, word)| {
                        text.find(*word)
                            .map(|start| (start, start + word.len(), id))
                    })
                    .min();
                assert_eq!(index.earliest_pattern(text), expected, "{text:?}");
            }
        }
    }
}
