use super::{ROMANIZE, trim_blocks};

pub(crate) fn romanization_preserves(needle: &str) -> bool {
    token_literal(needle) && token_ids(needle).next().is_none()
}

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

/// Spaced romanization separates replacements from their neighbors. A
/// space-free ASCII literal is either verbatim or inside one replacement.
/// Each scalar can prove several overlapping literals at the same offset.
#[derive(Clone)]
pub(crate) struct RomanizedToken(Box<[u8]>);
#[derive(Clone)]
pub(crate) struct RomanizedTokens(Box<[u64]>);

fn token_masks<T: Copy + Default>(
    words: &[&str],
    mut mark: impl FnMut(&mut T, usize),
) -> Option<Box<[T]>> {
    if words.len() > 64 || !words.iter().all(|word| token_literal(word)) {
        return None;
    }
    // An empty table proves the raw ASCII index suffices.
    let mut masks = Vec::new();
    for (pattern, word) in words.iter().enumerate() {
        for id in token_ids(word) {
            if masks.is_empty() {
                masks.resize(ROMANIZE.offsets.len(), T::default());
            }
            mark(&mut masks[id], pattern);
        }
    }
    Some(masks.into_boxed_slice())
}

fn mapped_text<'a, T>(masks: &[T], text: &'a str) -> (usize, &'a str) {
    if masks.is_empty() || text.is_ascii() {
        return (0, "");
    }
    let (left, right) = trim_blocks(text.len(), |range| text.as_bytes()[range].is_ascii());
    (left, &text[left..right])
}

impl RomanizedToken {
    pub(crate) fn build(needle: &str) -> Option<Self> {
        token_masks(&[needle], |hit, _| *hit = 1).map(Self)
    }

    // With one literal, any nonzero mask proves it. No deduplication is needed.
    #[inline(never)]
    pub(crate) fn find(&self, text: &str) -> Option<std::ops::Range<usize>> {
        let (base, mapped) = mapped_text(&self.0, text);
        mapped.char_indices().find_map(|(offset, ch)| {
            let start = base + offset;
            (self.0[ROMANIZE.value_id(ch)] != 0).then(|| start..start + ch.len_utf8())
        })
    }
}

impl RomanizedTokens {
    pub(crate) fn build(words: &[&str]) -> Option<Self> {
        token_masks(words, |mask, pattern| *mask |= 1u64 << pattern).map(Self)
    }

    // Only the first mapped occurrence of a literal can improve its proof.
    pub(crate) fn hits<'a>(
        &'a self,
        text: &'a str,
    ) -> impl Iterator<Item = (std::ops::Range<usize>, u64)> + 'a {
        let (base, mapped) = mapped_text(&self.0, text);
        let mut seen = 0;
        mapped.char_indices().filter_map(move |(offset, ch)| {
            let mask = self.0[ROMANIZE.value_id(ch)] & !seen;
            seen |= mask;
            let start = base + offset;
            (mask != 0).then(|| (start..start + ch.len_utf8(), mask))
        })
    }
}
