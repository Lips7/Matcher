use std::borrow::Cow;

use super::{
    ASCII_STAGES, CONFUSABLE, DELETE, DIACRITIC, NORMALIZE, Replacement, TextBuffer, Transform,
    VARIANT, scalar_mask,
};
use crate::views::NON_ASCII_FOLD;

// A collision only causes an unnecessary ordinary scan.
fn mark(ch: char) -> u64 {
    1 << (u32::from(ch) % 64)
}

pub(crate) fn deleted_marks(word: &str) -> u64 {
    word.chars()
        .filter(|&ch| scalar_mask(ch) & Transform::DELETE.bits() != 0)
        .fold(0, |bits, ch| bits | mark(ch))
}

// The caller has ruled out guards and spacing. Each removed scalar must be
// unable to contribute even a single byte to any ordinary occurrence.
pub(crate) fn delete_covers(text: &str, ordinary: Transform, marks: u64) -> bool {
    // ASCII_STAGES proves that an ordinary fold leaves every deleted
    // byte alone. Without a mark, none can occur in an indexed word.
    if marks == 0 && text.is_ascii() {
        return true;
    }
    text.chars().all(|ch| {
        let mask = scalar_mask(ch);
        mask & Transform::DELETE.bits() == 0
            || (mask & ordinary.bits() == 0 && marks & mark(ch) == 0)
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

    // These follow normalization in the scalar pipeline. Spaced and
    // contextual stages still need their own mapping machinery.
    const FOLDS: Self = Self::VARIANT.union(Self::DIACRITIC).union(Self::CONFUSABLE);
    pub(in crate::views) fn fused(self) -> bool {
        self.contains(Self::NORMALIZE)
            && self != Self::NORMALIZE
            && ASCII_STAGES.union(Self::FOLDS).contains(self)
    }

    pub(crate) fn compact_normalized(self, text: &str) -> bool {
        // Other stages may be omitted only if neither source nor
        // generated scalars can activate them.
        self.contains(ASCII_STAGES)
            && !text.is_ascii()
            && (self.fused() || !super::may_change(text, self.non_ascii_changes()))
    }

    pub(crate) fn compact_text<'a>(
        self,
        text: &'a str,
        buffer: &mut TextBuffer,
        covers: &mut bool,
    ) -> Cow<'a, str> {
        self.compact_with_gaps(text, buffer, covers, |_| {})
    }

    // A cut between two retained bytes is recorded in view coordinates.
    // This is enough for ID queries, even in the presence of expansions.
    pub(crate) fn compact_with_gaps<'a>(
        self,
        text: &'a str,
        buffer: &mut TextBuffer,
        covers: &mut bool,
        mut cut: impl FnMut(usize),
    ) -> Cow<'a, str> {
        let mut changes = compact_edits(self, text, covers);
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
                value.append_folded(&mut output, self);
            }
            cursor = end;
        }
        output.push_str(&text[cursor..]);
        Cow::Owned(output)
    }
}

// Map the first active stage for each source scalar. Newly generated
// scalars can still need later folds, e.g. ⾒ → 見 → 见.
pub(in crate::views) fn compact_edits<'a>(
    pipeline: Transform,
    text: &'a str,
    covers: &'a mut bool,
) -> impl Iterator<Item = (usize, usize, Replacement)> + 'a {
    debug_assert!(pipeline.fused() || !super::may_change(text, pipeline.non_ascii_changes()));
    let pipeline = pipeline & (ASCII_STAGES | Transform::FOLDS);
    let mut rest = text;
    std::iter::from_fn(move || {
        // Commit the cursor once per edit, including the final unchanged run.
        let mut chars = rest.chars();
        let next = chars.find_map(|ch| {
            let mask = scalar_mask(ch) & pipeline.bits();
            (mask != 0).then_some((ch, mask))
        });
        rest = chars.as_str();
        let (ch, mask) = next?;
        let end = text.len() - rest.len();
        let choice = if mask & Transform::DELETE.bits() != 0 {
            // A deletion may hide an ordinary match such as ™ → tm.
            let extra = pipeline.without(ASCII_STAGES).bits();
            if *covers
                && (mask & extra != 0
                    || mask & Transform::NORMALIZE.bits() != 0
                        && NORMALIZE.lookup(ch).is_some_and(|raw| {
                            raw.chars().any(|c| {
                                scalar_mask(c) & (Transform::DELETE.bits() | extra)
                                    != Transform::DELETE.bits()
                            })
                        }))
            {
                *covers = false;
            }
            Replacement {
                value: "",
                stage: &DELETE,
            }
        } else {
            let stage = [&NORMALIZE, &VARIANT, &DIACRITIC, &CONFUSABLE]
                .into_iter()
                .find(|stage| stage.flag.bits() & mask != 0)
                .expect("active fold in normalized pipeline");
            Replacement {
                value: stage.lookup(ch).expect("exact scalar mask"),
                stage,
            }
        };
        Some((end - ch.len_utf8(), end, choice))
    })
}

impl Replacement {
    pub(in crate::views) fn append_folded(self, output: &mut String, pipeline: Transform) {
        // Revisit only the output of an edit. ASCII can be copied because
        // all subsequent folds have no ASCII keys.
        if pipeline.intersects(Transform::FOLDS) && !self.value.is_ascii() {
            let later = pipeline
                & match self.stage.flag {
                    Transform::NORMALIZE => Transform::FOLDS,
                    Transform::VARIANT => Transform::DIACRITIC | Transform::CONFUSABLE,
                    Transform::DIACRITIC => Transform::CONFUSABLE,
                    _ => Transform::NONE,
                };
            if !later.is_empty() && super::may_change(self.value, later.bits()) {
                super::fold_into(self.value, output, later.stages());
                return;
            }
        }
        self.append(output);
    }
}
