use std::ops::ControlFlow;

use aho_corasick::{Input, automaton::OverlappingState};

use super::{Backend, Index};

/// A byte range and its index in the search dictionary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) pattern: usize,
}

impl Hit {
    pub(crate) fn new(start: usize, end: usize, pattern: usize) -> Self {
        Self {
            start,
            end,
            pattern,
        }
    }

    fn span(self) -> (usize, usize) {
        (self.start, self.end)
    }
}

const BLOCK: usize = 1024;

// Dense tables favor exhaustive scans. Early queries touch few states,
// often in different cache lines, and benefit from compact double arrays.
pub(crate) struct EarlyIndex {
    witness: daachorse::DoubleArrayAhoCorasick<u32>,
    first: daachorse::DoubleArrayAhoCorasick<u32>,
}

impl EarlyIndex {
    // A short serial scan preserves early exit. Only long negative prefixes
    // justify starting several independent DFA walks.
    const PREFIX: usize = 512;

    pub(crate) fn build(index: &Index, words: &[&str], seed: usize) -> Option<Box<Self>> {
        use aho_corasick::automaton::Automaton;
        let Index::Automaton {
            index: Backend::Dfa(dfa),
            ..
        } = index
        else {
            return None;
        };
        // Preserve the original prefilter and small cache-resident DFAs.
        if dfa.memory_usage() <= 1 << 20
            || dfa.prefilter().is_some()
            || !words.iter().all(|s| s.is_ascii())
        {
            return None;
        }
        Self::compile(index, words, seed)
    }

    fn compile(index: &Index, words: &[&str], seed: usize) -> Option<Box<Self>> {
        use daachorse::{DoubleArrayAhoCorasickBuilder, MatchKind};
        // A contained literal ending earlier always retires the search first.
        // Keep suffix ties for the same winner as the interleaved batch DFA.
        let proofs = words.iter().enumerate().filter_map(|(id, &word)| {
            let found = index.occurrences(word, |_, span| {
                if span.end < word.len() {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            });
            found.is_continue().then_some((word, id as u32))
        });
        let witness = DoubleArrayAhoCorasickBuilder::new()
            .use_prefilter(false)
            .build_with_values(proofs)
            .ok()?;

        // Undo the prefilter seed swap for priority only. Lexical order puts
        // prefixes first, so LeftmostFirst minimizes (start, end).
        let sorted = (0..words.len()).map(|i| {
            let id = if i == 0 {
                seed
            } else if i == seed {
                0
            } else {
                i
            };
            (words[id], id as u32)
        });
        let first = DoubleArrayAhoCorasickBuilder::new()
            .match_kind(MatchKind::LeftmostFirst)
            .use_prefilter(false)
            .build_with_values(sorted)
            .ok()?;
        Some(Box::new(Self { witness, first }))
    }

    #[inline]
    pub(crate) fn any(&self, index: &Index, text: &str) -> Option<usize> {
        let bytes = text.as_bytes();
        let end = bytes.len().min(Self::PREFIX);
        if let Some(hit) = self.witness.find_iter(&bytes[..end]).next() {
            return Some(hit.value() as usize);
        }
        if end == bytes.len() {
            return None;
        }
        index.witness_tail(bytes, end)
    }

    pub(crate) fn first_in(&self, index: &Index, text: &str) -> Option<Hit> {
        let bytes = text.as_bytes();
        if bytes.len() < Self::PREFIX + BLOCK {
            return self.find(bytes);
        }
        let overlap = index.max_pattern_len() - 1;
        if overlap >= BLOCK / 4 {
            return self.find(bytes);
        }
        let pos = Self::PREFIX - overlap;
        if let Some(hit) = self.find(&bytes[..Self::PREFIX])
            && hit.start <= pos
        {
            return Some(hit);
        }
        let pos = index.skip_empty_blocks(bytes, pos, overlap);
        self.find(&bytes[pos..])
            .map(|hit| Hit::new(pos + hit.start, pos + hit.end, hit.pattern))
    }

    fn find(&self, text: &[u8]) -> Option<Hit> {
        self.first
            .leftmost_find_iter(text)
            .next()
            .map(|m| Hit::new(m.start(), m.end(), m.value() as usize))
    }
}

impl Index {
    // A hit at the first matching end can lose only to a containing
    // literal that starts earlier. Inside that literal it must also be
    // among the earliest-ending hits. Include all ties, regardless of
    // automaton output order. At most one hit per start shares that end.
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

    fn skip_empty_blocks(&self, bytes: &[u8], mut pos: usize, overlap: usize) -> usize {
        debug_assert!(overlap < BLOCK);
        // Only an empty block proves progress in start order. Recheck the
        // first positive block with the leftmost scanner, including its tail.
        while bytes.len() - pos >= BLOCK {
            if self.witness_tail(&bytes[pos..pos + BLOCK], 0).is_some() {
                break;
            }
            pos += BLOCK - overlap;
        }
        pos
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
                let offset = if text.len() >= super::MIN_BLOCK_BYTES
                    && let Some(blocks) = self.plain_blocks(text)
                {
                    self.skip_empty_blocks(text.as_bytes(), blocks.offset, max_len - 1)
                } else {
                    start.offset(text)?
                };
                let input = Input::new(text).range(offset..);
                if *equal_width {
                    // Equal-width raw literals have the same ordering by end
                    // and start.
                    index
                        .find(input)
                        .map(|hit| Hit::new(hit.start(), hit.end(), hit.pattern().as_usize()))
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
                    return Some(Hit::new(span.start, span.end, id));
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
        let candidate = Hit::new(hit.start(), hit.end(), hit.pattern().as_usize());
        if best.is_none_or(|prior| candidate.span() < prior.span()) {
            best = Some(candidate);
        }
        let start = best?.start;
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
    let mut best = Hit::new(span.start, span.end, id);
    if span.start == 0 || span.len() == max_len {
        return best;
    }
    // Later hits end at or after span.end and are at most max_len bytes.
    // A better hit starts before span.start, so it ends by span.start + max_len
    // - 1.
    let from = text.floor_char_boundary(span.end.saturating_sub(max_len));
    let to = text.floor_char_boundary(text.len().min(span.start.saturating_add(max_len - 1)));
    let _: ControlFlow<()> = index.occurrences(&text[from..to], |id, span| {
        let candidate = Hit::new(from + span.start, from + span.end, id);
        if candidate.span() < best.span() {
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
            *best = Some(Hit::new(span.start, end, id));
            return ControlFlow::Break(());
        }
        if best.is_none_or(|prior| (span.start, span.end) < prior.span()) {
            *best = Some(Hit::new(span.start, span.end, id));
        }
        if equal_width
            || best
                .is_some_and(|prior| prior.start == 0 || end >= prior.start.saturating_add(max_len))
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
#[path = "../../tests/unit/search/first.rs"]
mod tests;
