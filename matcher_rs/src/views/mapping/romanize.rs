use super::{ROMANIZE, trim_blocks};

pub(crate) fn romanization_preserves(needle: &str) -> bool {
    token_literal(needle) && token_ids(needle).next().is_none()
}

/// A space-free ASCII match is either verbatim or inside one replacement.
/// Spaced romanization separates every replacement from its neighbors.
pub(crate) struct RomanizedToken(Box<[u64]>);

fn token_ids(needle: &str) -> impl Iterator<Item = usize> + '_ {
    let offsets = ROMANIZE.offsets;
    let end = u32::from_le_bytes(offsets[offsets.len() - 1]) as usize;
    // Surrounding spaces prevent a match from crossing entries.
    memchr::memmem::find_iter(&ROMANIZE.values.as_bytes()[..end], needle.as_bytes())
        .map(|start| offsets.partition_point(|o| u32::from_le_bytes(*o) as usize <= start))
}

fn token_literal(needle: &str) -> bool {
    !ROMANIZE.ascii_keys
        && !ROMANIZE.deletes
        && !needle.is_empty()
        && needle.is_ascii()
        && !needle.contains(' ')
}

impl RomanizedToken {
    pub(crate) fn build(needle: &str) -> Option<Self> {
        if !token_literal(needle) {
            return None;
        }
        let mut ids = token_ids(needle).peekable();
        if ids.peek().is_none() {
            return Some(Self(Box::default()));
        }
        let mut bits = vec![0u64; ROMANIZE.offsets.len().div_ceil(64)];
        for id in ids {
            bits[id / 64] |= 1 << (id % 64);
        }
        Some(Self(bits.into_boxed_slice()))
    }

    pub(crate) fn find(&self, text: &str) -> Option<std::ops::Range<usize>> {
        if self.0.is_empty() || text.is_ascii() {
            return None;
        }
        let (left, right) = trim_blocks(text.len(), |range| text.as_bytes()[range].is_ascii());
        text[left..right].char_indices().find_map(|(offset, ch)| {
            let start = left + offset;
            let id = ROMANIZE.value_id(ch);
            (self.0[id / 64] & (1 << (id % 64)) != 0).then(|| start..start + ch.len_utf8())
        })
    }

    #[cfg(feature = "diagnostics")]
    pub(crate) fn heap_bytes(&self) -> usize {
        size_of_val(&*self.0)
    }
}

/// Each replacement can prove several overlapping literals on one scalar.
pub(crate) struct RomanizedTokens(Box<[u64]>);

impl RomanizedTokens {
    pub(crate) fn build(words: &[&str]) -> Option<Self> {
        if words.len() > 64 || !words.iter().all(|word| token_literal(word)) {
            return None;
        }
        // An empty table still proves that the raw ASCII index suffices.
        let mut masks = Vec::new();
        for (pattern, word) in words.iter().enumerate() {
            for id in token_ids(word) {
                if masks.is_empty() {
                    masks.resize(ROMANIZE.offsets.len(), 0u64);
                }
                masks[id] |= 1 << pattern;
            }
        }
        Some(Self(masks.into_boxed_slice()))
    }

    // Only the first mapped occurrence of a literal can improve its proof.
    pub(crate) fn hits<'a>(
        &'a self,
        text: &'a str,
    ) -> impl Iterator<Item = (std::ops::Range<usize>, u64)> + 'a {
        let (left, right) = if self.0.is_empty() || text.is_ascii() {
            (0, 0)
        } else {
            trim_blocks(text.len(), |range| text.as_bytes()[range].is_ascii())
        };
        let mut seen = 0;
        text[left..right]
            .char_indices()
            .filter_map(move |(offset, ch)| {
                let mask = self.0[ROMANIZE.value_id(ch)] & !seen;
                seen |= mask;
                let start = left + offset;
                (mask != 0).then(|| (start..start + ch.len_utf8(), mask))
            })
    }

    #[cfg(feature = "diagnostics")]
    pub(crate) fn heap_bytes(&self) -> usize {
        size_of_val(&*self.0)
    }
}
