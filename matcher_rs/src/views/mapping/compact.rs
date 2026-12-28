use std::borrow::Cow;

use super::{ASCII_STAGES, DELETE, NORMALIZE, Replacement, TextBuffer, Transform, scalar_mask};
use crate::views::NON_ASCII_FOLD;

// A collision only causes an unnecessary ordinary scan.
fn mark(ch: char) -> u64 {
    1 << (u32::from(ch) % 64)
}

pub(crate) fn deleted_marks(word: &str) -> u64 {
    word.chars()
        .filter(|&ch| DELETE.replacement(ch).is_some())
        .fold(0, |bits, ch| bits | mark(ch))
}

// The caller has ruled out guards and spacing. Each removed scalar must be
// unable to contribute even a single byte to any ordinary occurrence.
pub(crate) fn delete_covers(text: &str, ordinary: Transform, marks: u64) -> bool {
    text.chars().all(|ch| {
        let mask = scalar_mask(ch);
        mask & Transform::DELETE.bits() == 0
            || (mask & ordinary.bits() == 0 && marks & mark(ch) == 0)
            || DELETE.replacement(ch).is_none()
    })
}

impl Transform {
    // Deletion cannot introduce new scalars. A non-ASCII normalization
    // result can activate a later stage, as in ⾒ → 見 → 见.
    pub(crate) fn non_ascii_changes(self) -> u16 {
        let extra = self.without(ASCII_STAGES).bits();
        if self.contains(Self::NORMALIZE) {
            extra | NON_ASCII_FOLD
        } else {
            extra
        }
    }

    pub(crate) fn compact_normalized(self, text: &str) -> bool {
        // A DELETE pair can use the same fused transform if no extra
        // stage changes the input or a generated normalization result.
        !text.is_ascii()
            && (self == ASCII_STAGES
                || (self.contains(ASCII_STAGES)
                    && !super::may_change(text, self.non_ascii_changes())))
    }

    pub(crate) fn compact_text<'a>(
        text: &'a str,
        buffer: &mut TextBuffer,
        covers: &mut bool,
    ) -> Cow<'a, str> {
        Self::compact_with_gaps(text, buffer, covers, |_| {})
    }

    // A cut between two retained bytes is recorded in view coordinates.
    // This is enough for ID queries, even in the presence of expansions.
    pub(crate) fn compact_with_gaps<'a>(
        text: &'a str,
        buffer: &mut TextBuffer,
        covers: &mut bool,
        mut cut: impl FnMut(usize),
    ) -> Cow<'a, str> {
        let mut changes = compact_edits(text, covers);
        let Some(first) = changes.next() else {
            return Cow::Borrowed(text);
        };
        let mut output = buffer.take(text.len());
        let mut cursor = 0;
        for (start, end, value) in std::iter::once(first).chain(changes) {
            output.push_str(&text[cursor..start]);
            if value.as_str().is_empty() {
                cut(output.len());
            } else {
                value.append(&mut output);
            }
            cursor = end;
        }
        output.push_str(&text[cursor..]);
        Cow::Owned(output)
    }
}

// Apply DELETE then NORMALIZE in one pass. The ordinary view can contain
// additional evidence if a deleted scalar would have folded to other text,
// e.g. ™ → tm. Keep that information across overlapping witness prefixes.
pub(in crate::views) fn compact_edits<'a>(
    text: &'a str,
    covers: &'a mut bool,
) -> impl Iterator<Item = (usize, usize, Replacement)> + 'a {
    text.char_indices().filter_map(move |(start, ch)| {
        let mask = scalar_mask(ch);
        if mask & ASCII_STAGES.bits() == 0 {
            return None;
        }
        let stage = if mask & Transform::DELETE.bits() != 0 && DELETE.replacement(ch).is_some() {
            if *covers
                && let Some(raw) = NORMALIZE.replacement(ch)
                && raw.chars().any(|c| DELETE.replacement(c).is_none())
            {
                *covers = false;
            }
            &DELETE
        } else {
            &NORMALIZE
        };
        let value = stage.replacement(ch)?;
        Some((start, start + ch.len_utf8(), Replacement { value, stage }))
    })
}
