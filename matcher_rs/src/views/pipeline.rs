use std::borrow::Cow;

use super::{
    Projected, ProjectionBuffer, TextBuffer, Transform,
    mapping::{
        COMBINING_MARKS, CONFUSABLE, DELETE, DELETE_KEEP_EMOJI, DIACRITIC, DIGIT, EMOJI, Mapping,
        NORMALIZE, NORMALIZE_ASCII_LOWERCASE_ONLY, NORMALIZE_KEEP_EMOJI, ROMANIZE,
        ROMANIZE_COMPACT, ROMANIZE_WITH_EMOJI, VARIANT, emit_composed_char, may_change,
        may_change_ascii, transform_with,
    },
};

pub(super) struct Stage {
    pub(super) flag: Transform,
    pub(super) mapping: &'static Mapping,
    pub(super) with_emoji: Option<&'static Mapping>,
}

macro_rules! define_pipeline {
    ($($(#[$doc:meta])* $flag:ident = $bit:literal $(=> $emoji:ident)?,)*) => {
        pub(super) const STAGES: &[Stage] = &[$(Stage {
            flag: Transform::$flag,
            mapping: &$flag,
            with_emoji: define_pipeline!(@optional $($emoji)?),
        },)*];
    };
    (@optional) => { None };
    (@optional $mapping:ident) => { Some(&$mapping) };
}
transform_stages!(define_pipeline);

impl Stage {
    const SPACED: Transform = Transform::ROMANIZE.union(Transform::EMOJI);

    // A stage can depend on an earlier edit even if its own mapping is unchanged.
    fn before(&self, flags: Transform) -> Option<&'static Mapping> {
        match self.flag {
            // Protect explicit digits before a compatibility or variant fold can
            // obscure them. The regular digit stage also handles generated digits.
            Transform::NORMALIZE | Transform::VARIANT if flags.contains(Transform::DIGIT) => {
                Some(&DIGIT)
            }
            _ if self.mapping.spaced() && flags.contains(Transform::DIACRITIC) => {
                Some(&COMBINING_MARKS)
            }
            _ => None,
        }
    }

    fn override_mapping(&self, flags: Transform) -> Option<&'static Mapping> {
        self.with_emoji.filter(|_| flags.contains(Transform::EMOJI))
    }

    pub(super) fn depends_on_context(&self, flags: Transform) -> bool {
        self.before(flags).is_some() || self.override_mapping(flags).is_some()
    }
}

impl Transform {
    pub(super) fn enabled(self) -> impl Iterator<Item = &'static Stage> + Clone {
        STAGES.iter().filter(move |stage| self.contains(stage.flag))
    }

    pub(super) fn has_contextual_stages(self) -> bool {
        self.enabled().any(|stage| stage.depends_on_context(self))
    }

    pub(super) fn stages(self) -> impl Iterator<Item = &'static Mapping> + Clone {
        let mut pending = self;
        self.enabled().flat_map(move |stage| {
            let before = stage.before(pending);
            if let Some(mapping) = before {
                pending = pending.without(mapping.flag);
            }
            let mapping = stage.override_mapping(self).unwrap_or(stage.mapping);
            before.into_iter().chain(std::iter::once(mapping))
        })
    }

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

    // Compose multiple scalar mappings over a bounded source prefix without
    // materializing intermediate transformed strings. `None` means the work
    // or output budget was exhausted and requires the exact fallback.
    pub(crate) fn probe_prefix_fused(
        self,
        text: &str,
        limit: usize,
        mut consume: impl FnMut(&[u8]) -> bool,
    ) -> Option<bool> {
        if self.spaced() {
            return None;
        }
        const MAX_STAGES: usize = STAGES.len();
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

    pub(crate) fn one_scalar_stage(self) -> bool {
        !self.spaced() && self.bits().count_ones() == 1
    }

    pub(crate) fn spaced(self) -> bool {
        self.intersects(Stage::SPACED)
    }

    // A generated token at either end requires a word edge. Typed spaces
    // stay in the literal and are never trimmed.
    pub(crate) fn rule_literal(self, input: &str) -> (Cow<'_, str>, bool, bool) {
        if !self.spaced() {
            return (self.apply(input), false, false);
        }
        let (mut left, mut right) = (false, false);
        let text = self.apply_stages(input, &mut TextBuffer::default(), |stage, text| {
            if stage.spaced() {
                let mut visible = text
                    .chars()
                    .map(|ch| stage.replacement(ch))
                    .filter(|v| *v != Some(""));
                left |= visible.clone().next().flatten().is_some();
                right |= visible.next_back().flatten().is_some();
            }
        });
        (text, left, right)
    }

    pub(crate) fn unchanged_by_delete(text: &str) -> bool {
        let bits = Self::DELETE.bits();
        if text.is_ascii() {
            return !may_change_ascii(text, bits);
        }
        !may_change(text, bits)
    }

    fn unchanged(self, text: &str) -> bool {
        let bits = self.bits();
        // ASCII prefixes favor the existing stage-specific fast paths.
        bits.count_ones() > 1
            && text.as_bytes().first().is_some_and(|byte| !byte.is_ascii())
            && !may_change(text, bits)
    }

    // Map nonempty hits through one transformation stage.
    // Reuse the last start scalar for nearby hits. Overlapping patterns
    // can begin earlier despite ending later, so rewind on a backward start.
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

    #[inline(always)]
    pub(crate) fn apply_with<'a>(self, input: &'a str, buffer: &mut TextBuffer) -> Cow<'a, str> {
        if self == Self::NONE {
            Cow::Borrowed(input)
        } else {
            self.transform_with(input, buffer)
        }
    }

    fn transform_with<'a>(self, input: &'a str, buffer: &mut TextBuffer) -> Cow<'a, str> {
        if self.unchanged(input) {
            return Cow::Borrowed(input);
        }
        if self.fused() {
            if input.is_ascii() {
                return (self & super::ASCII_STAGES).apply_stages(input, buffer, |_, _| {});
            }
            return self.compact_text(input, buffer, &mut false);
        }
        if self.bits().count_ones() >= 3
            && (Self::NORMALIZE | Self::DIACRITIC | Self::CONFUSABLE | Self::DIGIT).contains(self)
            && input.as_bytes().first().is_some_and(|b| !b.is_ascii())
        {
            let mut output = buffer.take(input.len());
            super::mapping::fold_into(input, &mut output, self.stages());
            return Cow::Owned(output);
        }
        self.apply_stages(input, buffer, |_, _| {})
    }

    fn apply_stages<'a>(
        self,
        input: &'a str,
        buffer: &mut TextBuffer,
        mut before: impl FnMut(&Mapping, &str),
    ) -> Cow<'a, str> {
        let mut text = Cow::Borrowed(input);
        for stage in self.stages() {
            before(stage, &text);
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
        let pipeline = if self.fused() {
            if !input.is_ascii() {
                return Projected::compact_normalized(self, input, buffer, &mut false);
            }
            self & super::ASCII_STAGES
        } else {
            self
        };
        for stage in pipeline.stages() {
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
