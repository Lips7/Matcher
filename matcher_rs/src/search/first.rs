use super::{Backend, Index, Start};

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
}

const BLOCK: usize = 1024;

impl Index {
    // Probe the beginning before loading independent lanes from distant
    // parts of the text. The tail replays at most max_len - 1 bytes.
    const PREFIX: usize = 512;

    // Before entering a vector scan, give early witnesses the same
    // short probe as the interleaved and independent DFA paths.
    #[inline]
    pub(crate) fn probe_any(&self, text: &str) -> Option<usize> {
        let dfa = self.dfa()?;
        let (state, _) = dfa.probe(&text.as_bytes()[..text.len().min(16)])?;
        Some(dfa.longest(state))
    }

    #[inline]
    pub(crate) fn plain_any(&self, text: &str) -> Option<usize> {
        let Some((dfa, start)) = self.unfiltered_dfa() else {
            return self.any_pattern(text);
        };
        // A vector fallback may leave less than one long block. Preserve
        // the independent scans after skipping any ASCII-only prefix.
        let bytes = match start {
            Start::Any => text.as_bytes(),
            Start::NonAscii => super::start::ascii_prefix(text)?.1.as_bytes(),
            Start::Shared(_) => return self.any_pattern(text),
        };
        // A witness can come from any lane. Keep this serial probe short
        // even when earliest-start queries profit from a longer prefix.
        let end = bytes.len().min(16);
        if let Some((s, _)) = dfa.probe(&bytes[..end]) {
            return Some(dfa.longest(s));
        }
        if end == bytes.len() {
            return None;
        }
        self.witness_tail(bytes, 0)
    }

    #[inline]
    pub(crate) fn plain_first(&self, text: &str) -> Option<Hit> {
        let Some((dfa, Start::Any)) = self.unfiltered_dfa() else {
            return self.earliest_pattern(text);
        };
        let bytes = text.as_bytes();
        let end = bytes.len().min(Self::PREFIX);
        if let Some((s, pos)) = dfa.probe(&bytes[..end]) {
            return Some(dfa.refine(bytes, s, pos));
        }
        if end == bytes.len() {
            return None;
        }
        let overlap = dfa.max_pattern_len() - 1;
        let mut pos = end.saturating_sub(overlap);
        if overlap < BLOCK / 4 {
            pos = self.skip_empty_blocks(bytes, pos, overlap);
        }
        dfa.earliest(bytes, pos)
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
                if *equal_width {
                    index.find(text.as_bytes(), offset)
                } else {
                    match index {
                        Backend::Dfa(dfa) => dfa.earliest(text.as_bytes(), offset),
                        Backend::General(dfa) => dfa.earliest(text.as_bytes(), offset),
                    }
                }
            }
            Self::Prefix(p) => p.index.first(p.patterns(), text),
            Self::Charwise(index) => index.earliest(text),
            Self::Bytewise(index) => index.index.earliest(text),
            Self::Literal { finder, .. } => finder
                .find(text.as_bytes())
                .map(|start| Hit::new(start, start + finder.needle().len(), 0)),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/first.rs"]
mod tests;
