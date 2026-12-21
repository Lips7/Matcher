use std::borrow::Cow;

use super::{
    ProcessType, Projected, ProjectionBuffer, TextBuffer,
    mapping::{
        DELETE, EMOJI, Mapping, NORMALIZE, NORMALIZE_ASCII_LOWERCASE_ONLY, ROMANIZE, ROMANIZE_CHAR,
        VARIANT, emit_composed_char, may_change, may_change_ascii, transform, transform_with,
    },
};

const STAGES: [&Mapping; 6] = [
    &VARIANT,
    &DELETE,
    &NORMALIZE,
    &ROMANIZE,
    &ROMANIZE_CHAR,
    &EMOJI,
];

impl ProcessType {
    pub(super) fn stages(self) -> impl Iterator<Item = &'static Mapping> {
        // Bits 1 through 6 index STAGES; bit 0 is NONE and unknown bits are
        // ignored.
        let mut bits = (self & (Self::all() - Self::NONE)).bits();
        std::iter::from_fn(move || {
            if bits == 0 {
                return None;
            }
            let index = bits.trailing_zeros() as usize - 1;
            bits &= bits - 1;
            Some(STAGES[index])
        })
    }

    /// Feed a bounded input prefix through a single transformation. A positive
    /// witness is sound even if the rest of the view is never produced.
    pub(crate) fn probe_prefix(
        self,
        text: &str,
        limit: usize,
        mut consume: impl FnMut(&[u8]) -> bool,
    ) -> bool {
        let mut stages = self.stages();
        let Some(stage) = stages.next() else {
            return false;
        };
        if stages.next().is_some() {
            return false;
        }

        let mut encoded = [0; 4];
        for (offset, ch) in text.char_indices() {
            if offset >= limit {
                break;
            }
            let bytes = if let Some(value) = stage.replacement(ch) {
                value.as_bytes()
            } else {
                ch.encode_utf8(&mut encoded).as_bytes()
            };
            if consume(bytes) {
                return true;
            }
        }
        false
    }

    /// Compose multiple scalar mappings over a bounded source prefix without
    /// materializing intermediate transformed strings. `None` means the work
    /// or output budget was exhausted and requires the exact fallback.
    pub(crate) fn probe_prefix_fused(
        self,
        text: &str,
        limit: usize,
        mut consume: impl FnMut(&[u8]) -> bool,
    ) -> Option<bool> {
        const MAX_STAGES: usize = 6;
        // Work counts mapping lookups and terminal consumer calls. Terminal
        // replacements are passed through as whole byte slices.
        const MAX_WORK: usize = 96;
        const MAX_OUTPUT_BYTES: usize = 128;

        let mut stages = [&VARIANT; MAX_STAGES];
        let mut stage_count = 0;
        for stage in self.stages() {
            if stage_count == MAX_STAGES {
                return None;
            }
            stages[stage_count] = stage;
            stage_count += 1;
        }
        if stage_count < 2 {
            return None;
        }

        let mut work_left = MAX_WORK;
        let mut output_bytes_left = MAX_OUTPUT_BYTES;
        let mut encoded = [0; 4];
        for (offset, ch) in text.char_indices() {
            if offset >= limit {
                break;
            }
            match emit_composed_char(
                ch,
                &stages[..stage_count],
                &mut work_left,
                &mut output_bytes_left,
                &mut encoded,
                &mut consume,
            ) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => return None,
            }
        }
        Some(false)
    }

    pub(crate) fn one_stage(self) -> bool {
        self != Self::NONE && self.bits().count_ones() == 1
    }

    pub(crate) fn unchanged_through_delete(self, text: &str) -> bool {
        let bits = (self & (Self::VARIANT_NORM | Self::DELETE)).bits();
        if text.is_ascii() {
            return !may_change_ascii(text, bits);
        }
        !may_change(text, bits)
    }

    fn unchanged(self, text: &str) -> bool {
        let bits = self.bits() & !Self::NONE.bits();
        // ASCII prefixes favor the existing stage-specific fast paths.
        bits.count_ones() > 1
            && text.as_bytes().first().is_some_and(|byte| !byte.is_ascii())
            && !may_change(text, bits)
    }

    /// Map nonempty hits through one transformation stage.
    /// Reuse the last start scalar for nearby hits. Overlapping patterns
    /// can begin earlier despite ending later, so rewind on a backward start.
    pub(crate) fn source_ranges(
        self,
        input: &str,
    ) -> impl FnMut(std::ops::Range<usize>) -> std::ops::Range<usize> + '_ {
        let (mut source, mut view) = (0, 0);
        move |span| {
            let stage = self.stages().next().expect("one transform stage");
            if span.start < view {
                (source, view) = (0, 0);
            }
            let base = source;
            let mut end = view;
            for (offset, ch) in input[base..].char_indices() {
                if end <= span.start {
                    (source, view) = (base + offset, end);
                }
                end += stage.replacement(ch).map_or(ch.len_utf8(), str::len);
                if end >= span.end {
                    return source..base + offset + ch.len_utf8();
                }
            }
            unreachable!("match lies within the transformed view")
        }
    }

    /// Recover source scalars covering a nonempty single-stage output hit.
    /// Walking backwards skips output after the hit. The first scalar whose
    /// output crosses that skip supplies the end; the scalar reaching the
    /// skip plus hit length supplies the start. Deleted scalars add no width.
    pub(crate) fn source_range_from_end(
        self,
        input: &str,
        skip: usize,
        len: usize,
    ) -> std::ops::Range<usize> {
        let mut stages = self.stages();
        let stage = stages.next().expect("source range requires one stage");
        debug_assert!(stages.next().is_none());
        let ascii_fixed = !stage.ascii_keys
            || (std::ptr::eq(stage, &NORMALIZE) && NORMALIZE_ASCII_LOWERCASE_ONLY);
        let mut width = 0;
        let mut end = None;
        let mut cursor = input.len();
        while cursor > 0 {
            if ascii_fixed
                && width <= skip
                && skip - width >= 64
                && cursor >= 64
                && input.as_bytes()[cursor - 64..cursor].is_ascii()
            {
                cursor -= 64;
                width += 64;
                continue;
            }
            let ch = input[..cursor]
                .chars()
                .next_back()
                .expect("nonempty source");
            let offset = cursor - ch.len_utf8();
            width += stage.replacement(ch).map_or(ch.len_utf8(), str::len);
            if width > skip && end.is_none() {
                end = Some(cursor);
            }
            if width >= skip + len {
                return offset..end.expect("hit ends within view");
            }
            cursor = offset;
        }
        unreachable!("hit starts within view")
    }

    pub(crate) fn apply(self, input: &str) -> Cow<'_, str> {
        self.apply_with(input, &mut TextBuffer::default())
    }

    pub(crate) fn apply_with<'a>(self, input: &'a str, buffer: &mut TextBuffer) -> Cow<'a, str> {
        if self == Self::NONE || self.unchanged(input) {
            return Cow::Borrowed(input);
        }
        let mut text = Cow::Borrowed(input);
        for stage in self.stages() {
            if let Some(output) = transform_with(&text, stage, buffer) {
                buffer.recycle(text);
                text = Cow::Owned(output);
            }
        }
        text
    }

    pub(crate) fn projected(self, input: &str) -> Projected<'_> {
        self.projected_with(input, &mut ProjectionBuffer::default())
    }

    pub(crate) fn projected_with<'a>(
        self,
        input: &'a str,
        buffer: &mut ProjectionBuffer,
    ) -> Projected<'a> {
        let mut view = Projected::new(input);
        if self == Self::NONE || self.unchanged(input) {
            return view;
        }
        for stage in self.stages() {
            if let Some(next) = view.transform_with(stage, buffer) {
                if matches!(view.text, Cow::Owned(_)) {
                    view.recycle(buffer);
                }
                view = next;
            }
        }
        view
    }
}

/// Apply each enabled transformation in ascending bit order.
pub fn text_process<'a>(process_type: ProcessType, text: &'a str) -> Cow<'a, str> {
    process_type.apply(text)
}

fn reduce_text_process_inner<'a>(
    process_type: ProcessType,
    text: &'a str,
    overwrite_replace: bool,
) -> Vec<Cow<'a, str>> {
    let mut outputs = vec![Cow::Borrowed(text)];
    for stage in process_type.stages() {
        let current = outputs.last_mut().expect("seeded with original text");
        if let Some(output) = transform(current.as_ref(), stage) {
            if overwrite_replace && !std::ptr::eq(stage, &DELETE) {
                *current = Cow::Owned(output);
            } else {
                outputs.push(Cow::Owned(output));
            }
        }
    }
    outputs
}

/// Apply transformations and retain every changed intermediate form.
pub fn reduce_text_process<'a>(process_type: ProcessType, text: &'a str) -> Vec<Cow<'a, str>> {
    reduce_text_process_inner(process_type, text, false)
}

/// Apply transformations, overwriting replace stages while preserving Delete
/// boundaries.
pub fn reduce_text_process_emit<'a>(process_type: ProcessType, text: &'a str) -> Vec<Cow<'a, str>> {
    reduce_text_process_inner(process_type, text, true)
}
