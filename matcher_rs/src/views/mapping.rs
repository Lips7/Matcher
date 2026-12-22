pub(crate) mod required;
use super::{TextBuffer, Transform};

#[derive(Clone, Copy)]
enum MappingPolicy {
    Ordinary,
    PreserveEmoji,
    Compact,
    DeletionsOnly,
    StripEmojiModifiers,
}

pub(super) struct Mapping {
    pub(super) ascii_keys: bool,
    policy: MappingPolicy,
    bit: u16,
    top: &'static [[u8; 2]],
    pages: &'static [[u8; 2]],
    offsets: &'static [[u8; 4]],
    values: &'static str,
}

macro_rules! mapping {
    ($name:literal, $bit:expr) => {
        Mapping::new(
            $bit,
            include!(concat!(env!("OUT_DIR"), "/", $name, ".ascii_keys.rs")),
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".top"))
                .as_chunks::<2>()
                .0,
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".pages"))
                .as_chunks::<2>()
                .0,
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".offsets"))
                .as_chunks::<4>()
                .0,
            include_str!(concat!(env!("OUT_DIR"), "/", $name, ".values")),
        )
    };
}

pub(super) static VARIANT: Mapping = mapping!("variant", Transform::VARIANT.bits());
pub(super) static DELETE: Mapping = mapping!("delete", Transform::DELETE.bits());
pub(super) static NORMALIZE: Mapping = mapping!("normalize", Transform::NORMALIZE.bits());
pub(super) static ROMANIZE: Mapping = mapping!("romanize", Transform::ROMANIZE.bits());
pub(super) static ROMANIZE_COMPACT: Mapping = Mapping {
    bit: Transform::ROMANIZE_COMPACT.bits(),
    policy: MappingPolicy::Compact,
    ..ROMANIZE
};
pub(super) static EMOJI: Mapping = mapping!("emoji", Transform::EMOJI.bits());

pub(super) static DIACRITIC: Mapping = mapping!("diacritic", Transform::DIACRITIC.bits());
// Only drop combining marks before tokenization. The full stage also
// folds Latin letters in generated names, e.g. piñata.
pub(super) static COMBINING_MARKS: Mapping = Mapping {
    policy: MappingPolicy::DeletionsOnly,
    ..DIACRITIC
};
pub(super) static CONFUSABLE: Mapping = mapping!("confusable", Transform::CONFUSABLE.bits());
pub(super) static DIGIT: Mapping = mapping!("digit", Transform::DIGIT.bits());
// Strip invisible modifiers before deciding where syllables meet. Emoji
// names are still rendered by the final stage.
pub(super) static ROMANIZE_WITH_EMOJI: Mapping = Mapping {
    policy: MappingPolicy::StripEmojiModifiers,
    ..ROMANIZE
};
pub(super) static DELETE_KEEP_EMOJI: Mapping = Mapping {
    policy: MappingPolicy::PreserveEmoji,
    ..DELETE
};
pub(super) static NORMALIZE_KEEP_EMOJI: Mapping = Mapping {
    policy: MappingPolicy::PreserveEmoji,
    ..NORMALIZE
};

include!(concat!(env!("OUT_DIR"), "/normalize_ascii_lowercase.rs"));
static BMP_MASK: &[[u8; 2]] = include_bytes!(concat!(env!("OUT_DIR"), "/transform_bmp_mask.bin"))
    .as_chunks::<2>()
    .0;

pub(super) fn change_mask(text: &str) -> u16 {
    let mut mask = 0;
    for ch in text.chars() {
        let code = ch as usize;
        if code >= BMP_MASK.len() {
            return u16::MAX;
        }
        mask |= u16::from_le_bytes(BMP_MASK[code]);
    }
    mask
}

// An astral scalar conservatively requires the full transform pipeline.
fn scalar_mask(ch: char) -> u16 {
    BMP_MASK
        .get(ch as usize)
        .copied()
        .map(u16::from_le_bytes)
        .unwrap_or(u16::MAX)
}

pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    text.chars().any(|ch| scalar_mask(ch) & bits != 0)
}

impl Transform {
    // These four scalar folds run in pipeline order. Skip untouched runs
    // and feed replacements only through the remaining folds.
    pub(super) fn fold_into(self, text: &str, output: &mut String) {
        let mut cursor = 0;
        for (offset, ch) in text.char_indices() {
            let mask = scalar_mask(ch) & self.bits();
            if mask == 0 {
                continue;
            }
            let mut rest = self;
            for stage in self.enabled() {
                rest = rest.without(stage.flag);
                if stage.flag.bits() & mask == 0 {
                    continue;
                }
                let stage = stage.mapping;
                if let Some(value) = stage.replacement(ch) {
                    output.push_str(&text[cursor..offset]);
                    if rest.is_empty() {
                        output.push_str(value);
                    } else {
                        rest.fold_into(value, output);
                    }
                    cursor = offset + ch.len_utf8();
                    break;
                }
            }
        }
        output.push_str(&text[cursor..]);
    }
}

pub(super) fn may_change_ascii(text: &str, bits: u16) -> bool {
    text.bytes()
        .any(|byte| u16::from_le_bytes(BMP_MASK[byte as usize]) & bits != 0)
}

impl Mapping {
    // All indices and string boundaries used by lookup are validated here.
    const fn new(
        bit: u16,
        ascii_keys: bool,
        top: &'static [[u8; 2]],
        pages: &'static [[u8; 2]],
        offsets: &'static [[u8; 4]],
        values: &'static str,
    ) -> Self {
        assert!(top.len() == 0x1100);
        assert!(pages.len() >= 256 && pages.len().is_multiple_of(256));
        assert!(!offsets.is_empty());
        let mut i = 0;
        while i < top.len() {
            assert!((u16::from_le_bytes(top[i]) as usize) < pages.len() / 256);
            i += 1;
        }
        i = 0;
        while i < pages.len() {
            assert!((u16::from_le_bytes(pages[i]) as usize) < offsets.len());
            i += 1;
        }
        i = 0;
        let mut previous = 0;
        while i < offsets.len() {
            let offset = u32::from_le_bytes(offsets[i]) as usize;
            assert!(offset >= previous && values.is_char_boundary(offset));
            previous = offset;
            i += 1;
        }
        // A nonempty replacement begins at or before previous - 1.
        assert!(values.is_empty() || previous + 7 <= values.len());
        Self {
            bit,
            ascii_keys,
            policy: MappingPolicy::Ordinary,
            top,
            pages,
            offsets,
            values,
        }
    }

    #[inline]
    pub(super) fn replacement(&self, ch: char) -> Option<&'static str> {
        match self.policy {
            MappingPolicy::DeletionsOnly => return self.lookup(ch).filter(|v| v.is_empty()),
            MappingPolicy::PreserveEmoji if EMOJI.lookup(ch).is_some() => return None,
            MappingPolicy::StripEmojiModifiers if EMOJI.lookup(ch) == Some("") => return Some(""),
            _ => {}
        }
        let code = ch as usize;
        if code < BMP_MASK.len() {
            if u16::from_le_bytes(BMP_MASK[code]) & self.bit == 0 {
                return None;
            }
            // A set BMP bit proves a mapping exists. If its interned values
            // are empty, every mapping in this stage deletes the scalar.
            if self.values.is_empty() {
                return Some("");
            }
        }
        self.lookup(ch)
    }

    #[inline]
    fn lookup(&self, ch: char) -> Option<&'static str> {
        let code = ch as usize;
        // SAFETY: lookup is called only with a char's code point. The
        // constructor validates the page and ID indices and the ordered
        // UTF-8 boundaries of every offset.
        unsafe {
            let page = u16::from_le_bytes(*self.top.get_unchecked(code >> 8)) as usize;
            let id =
                u16::from_le_bytes(*self.pages.get_unchecked((page << 8) | (code & 255))) as usize;
            if id == 0 {
                return None;
            }
            let start = u32::from_le_bytes(*self.offsets.get_unchecked(id - 1)) as usize;
            let end = u32::from_le_bytes(*self.offsets.get_unchecked(id)) as usize;
            let value = self.values.get_unchecked(start..end);
            Some(self.output(value))
        }
    }

    #[inline]
    fn output(&self, value: &'static str) -> &'static str {
        if matches!(self.policy, MappingPolicy::Compact) {
            &value[1..value.len() - 1]
        } else {
            value
        }
    }

    #[cfg(test)]
    fn lookup_safe(&self, code: usize) -> Option<&'static str> {
        let page = u16::from_le_bytes(self.top[code >> 8]) as usize;
        let id = u16::from_le_bytes(self.pages[(page << 8) | (code & 255)]) as usize;
        (id != 0).then(|| {
            let value = &self.values[u32::from_le_bytes(self.offsets[id - 1]) as usize
                ..u32::from_le_bytes(self.offsets[id]) as usize];
            self.output(value)
        })
    }
}

pub(super) fn emit_composed_char(
    ch: char,
    stages: &[&'static Mapping],
    work_left: &mut usize,
    output_bytes_left: &mut usize,
    encoded: &mut [u8; 4],
    consume: &mut impl FnMut(&[u8]) -> bool,
) -> Option<bool> {
    *work_left = work_left.checked_sub(1)?;
    let Some((stage, remaining_stages)) = stages.split_first() else {
        let bytes = ch.encode_utf8(encoded).as_bytes();
        *output_bytes_left = output_bytes_left.checked_sub(bytes.len())?;
        return Some(consume(bytes));
    };

    if let Some(replacement) = stage.replacement(ch) {
        if remaining_stages.is_empty() {
            if replacement.is_empty() {
                return Some(false);
            }
            *work_left = work_left.checked_sub(1)?;
            *output_bytes_left = output_bytes_left.checked_sub(replacement.len())?;
            return Some(consume(replacement.as_bytes()));
        }
        for next in replacement.chars() {
            let result = emit_composed_char(
                next,
                remaining_stages,
                work_left,
                output_bytes_left,
                encoded,
                consume,
            );
            if result != Some(false) {
                return result;
            }
        }
        Some(false)
    } else {
        emit_composed_char(
            ch,
            remaining_stages,
            work_left,
            output_bytes_left,
            encoded,
            consume,
        )
    }
}

#[inline]
fn trim_blocks(len: usize, unchanged: impl Fn(std::ops::Range<usize>) -> bool) -> (usize, usize) {
    let mut left = 0;
    let mut right = len;
    while right - left >= 64 && unchanged(left..left + 64) {
        left += 64;
    }
    while right - left >= 64 && unchanged(right - 64..right) {
        right -= 64;
    }
    (left, right)
}

// Keep the backing pool with a projected edit so short writes can
// safely read past the replacement, even when the edit is buffered.
pub(super) struct Replacement {
    value: &'static str,
    stage: &'static Mapping,
}

impl Replacement {
    pub(super) fn as_str(&self) -> &'static str {
        self.value
    }

    #[inline]
    pub(super) fn append(self, output: &mut String) {
        let Self { value, stage } = self;
        if (1..=8).contains(&value.len()) {
            debug_assert!(value.as_ptr().addr() >= stage.values.as_ptr().addr());
            debug_assert!(
                value.as_ptr().addr() + 8 <= stage.values.as_bytes().as_ptr_range().end.addr()
            );
            output.reserve(8);
            // SAFETY: nonempty edits point into this stage's padded string
            // pool. Read through the pool pointer to include trailing bytes.
            // Only the UTF-8 replacement itself becomes visible.
            unsafe {
                let bytes = output.as_mut_vec();
                let len = bytes.len();
                let src = stage.values.as_ptr().with_addr(value.as_ptr().addr());
                bytes.as_mut_ptr().add(len).copy_from_nonoverlapping(src, 8);
                bytes.set_len(len + value.len());
            }
        } else {
            output.push_str(value);
        }
    }
}

impl Mapping {
    pub(super) fn spaced(&self) -> bool {
        Transform(self.bit).spaced()
    }
}

// Generated separators share an adjacent space. Source spaces always retain
// their original spans, including spaces after a deleted joiner.
fn contextual_edits(
    text: &str,
    stage: &'static Mapping,
) -> impl Iterator<Item = (usize, usize, &'static str)> {
    let mut cursor = 0;
    let mut space = true; // No separator before the first visible character.
    edits(text, stage).map(move |(start, end, mut value)| {
        if stage.spaced() {
            if start != cursor {
                space = text[..start].ends_with(' ');
            }
            if !value.is_empty() {
                if space {
                    value = &value[1..];
                }
                let next = text[end..]
                    .chars()
                    .find(|&ch| stage.replacement(ch) != Some(""));
                if matches!(next, None | Some(' ')) {
                    value = &value[..value.len() - 1];
                }
                space = value.ends_with(' ');
            }
            cursor = end;
        }
        (start, end, value)
    })
}

pub(super) fn projected_edits(
    text: &str,
    stage: &'static Mapping,
) -> impl Iterator<Item = (usize, usize, Replacement)> {
    contextual_edits(text, stage)
        .map(move |(start, end, value)| (start, end, Replacement { value, stage }))
}

pub(super) fn edits<'a>(
    text: &'a str,
    stage: &'static Mapping,
) -> impl Iterator<Item = (usize, usize, &'static str)> + 'a {
    let (left, right) = if !stage.ascii_keys {
        trim_blocks(text.len(), |range| text.as_bytes()[range].is_ascii())
    } else if std::ptr::eq(stage, &NORMALIZE) && NORMALIZE_ASCII_LOWERCASE_ONLY {
        trim_blocks(text.len(), |range| {
            text.get(range)
                .is_some_and(|block| super::ascii::ascii_uppercase(block) == Some(false))
        })
    } else {
        (0, text.len())
    };
    // Each skipped block is ASCII, so both offsets are UTF-8 boundaries.
    text[left..right]
        .char_indices()
        .filter_map(move |(start, ch)| {
            let start = left + start;
            stage
                .replacement(ch)
                .map(|value| (start, start + ch.len_utf8(), value))
        })
}

#[cfg(test)]
fn transform(text: &str, stage: &'static Mapping) -> Option<String> {
    transform_with(text, stage, &mut TextBuffer::default())
}

pub(super) fn transform_with(
    text: &str,
    stage: &'static Mapping,
    buffer: &mut TextBuffer,
) -> Option<String> {
    if std::ptr::eq(stage, &NORMALIZE)
        && NORMALIZE_ASCII_LOWERCASE_ONLY
        && let Some(uppercase) = super::ascii::ascii_uppercase(text)
    {
        return uppercase.then(|| buffer.lowercase(text));
    }
    // A stage with no replacement bytes only deletes scalars. For ASCII,
    // each scalar is one byte and the BMP mask gives the same membership.
    if stage.values.is_empty() && text.is_ascii() {
        return ascii_delete(text, stage, buffer);
    }
    if !stage.ascii_keys && text.is_ascii() {
        return None;
    }
    let mut changes = contextual_edits(text, stage);
    let mut edit = changes.next()?;
    // Romanization often expands text. Reserve extra space within the cache
    // limit.
    let expanding =
        stage.bit & (Transform::ROMANIZE.bits() | Transform::ROMANIZE_COMPACT.bits()) != 0;
    let capacity = if expanding && text.len() <= super::buffer::CACHE_BYTES / 2 {
        text.len() * 2
    } else {
        text.len()
    };
    let mut output = buffer.take(capacity + 7);
    let mut cursor = 0;
    loop {
        let (start, end, value) = edit;
        if cursor != start {
            output.push_str(&text[cursor..start]);
        }
        Replacement { value, stage }.append(&mut output);
        cursor = end;
        let Some(next) = changes.next() else { break };
        edit = next;
    }
    output.push_str(&text[cursor..]);
    Some(output)
}

// Keep byte compaction out of the shared Unicode edit loop.
#[inline(never)]
fn ascii_delete(text: &str, stage: &'static Mapping, buffer: &mut TextBuffer) -> Option<String> {
    debug_assert!(text.is_ascii());
    let keep = |byte: u8| u16::from_le_bytes(BMP_MASK[usize::from(byte)]) & stage.bit == 0;
    let first = text.bytes().position(|byte| !keep(byte))?;
    let mut bytes = buffer.take(text.len()).into_bytes();
    bytes.clear();
    bytes.extend_from_slice(&text.as_bytes()[..first]);
    let mut written = first;
    for &byte in &text.as_bytes()[first + 1..] {
        // SAFETY: The caller checks ASCII. Capacity from buffer.take covers
        // the input, and written never exceeds the number of processed bytes.
        unsafe { bytes.as_mut_ptr().add(written).write(byte) };
        written += usize::from(keep(byte));
    }
    // SAFETY: The prefix and each retained byte are initialized without gaps.
    // All bytes are ASCII, so the resulting string is valid UTF-8.
    unsafe {
        bytes.set_len(written);
        Some(String::from_utf8_unchecked(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Transform;

    fn scalar_transform(text: &str, stage: &Mapping) -> Option<String> {
        let mut changed = false;
        let mut output = String::new();
        let mut generated_space = false;
        for ch in text.chars() {
            if let Some(value) = stage.replacement(ch) {
                changed = true;
                if stage.spaced() && !value.is_empty() {
                    output.push_str(if output.is_empty() || output.ends_with(' ') {
                        value.trim_start()
                    } else {
                        value
                    });
                    generated_space = true;
                } else {
                    output.push_str(value);
                }
            } else {
                if generated_space && ch == ' ' {
                    output.pop();
                }
                generated_space = false;
                output.push(ch);
            }
        }
        if generated_space {
            output.pop();
        }
        changed.then_some(output)
    }

    #[test]
    fn ascii_delete_matches_scalar_and_preserves_offsets() {
        use std::borrow::Cow;

        assert!(DELETE.values.is_empty());
        let ascii: String = (0..=127u8).map(char::from).collect();
        for text in ["", "abc123", "!\0", ascii.as_str(), "a!b\0c"] {
            let expected = scalar_transform(text, &DELETE);
            assert_eq!(transform(text, &DELETE), expected);
            let output = Transform::DELETE.apply(text);
            assert_eq!(output.as_ref(), expected.as_deref().unwrap_or(text));
            if expected.is_none() {
                assert!(matches!(output, Cow::Borrowed(_)));
            }
        }

        let text = "a!b\0c";
        let projected = super::super::projection::Projected::new(text)
            .transform(&DELETE)
            .unwrap();
        let origins: Vec<_> = text
            .char_indices()
            .filter(|&(_, ch)| DELETE.replacement(ch).is_none())
            .map(|(offset, _)| offset)
            .collect();
        assert_eq!(projected.text.len(), origins.len());
        for (offset, origin) in origins.into_iter().enumerate() {
            assert_eq!(projected.original(offset..offset + 1), origin..origin + 1);
        }
    }

    #[test]
    fn ascii_delete_reuses_buffer_at_boundaries() {
        let mut buffer = TextBuffer::default();
        for _ in 0..3 {
            for len in [0, 1, 63, 64, 65, 4095, 4096, 4097] {
                for text in [
                    "a".repeat(len),
                    "!".repeat(len),
                    if len == 0 {
                        String::new()
                    } else {
                        format!("!{}", "a".repeat(len - 1))
                    },
                    if len == 0 {
                        String::new()
                    } else {
                        format!("{}!", "a".repeat(len - 1))
                    },
                ] {
                    let actual = transform_with(&text, &DELETE, &mut buffer);
                    assert_eq!(actual, scalar_transform(&text, &DELETE));
                    if let Some(output) = actual {
                        buffer.recycle(std::borrow::Cow::Owned(output));
                    }
                }
            }
        }
    }

    #[test]
    fn diacritic_only_strips_latin_letters_and_basic_combining_marks() {
        let text = "é e\u{0301} \u{1abf}\u{1dca}\u{1dd4}\u{036f} Ελληνικά";
        assert_eq!(
            Transform::DIACRITIC.apply(text),
            "e e \u{1abf}\u{1dca}\u{1dd4} Ελληνικά"
        );
    }

    #[test]
    fn romanize_variants_share_values_with_distinct_spacing() {
        for (text, spaced, plain) in [
            ("中a文", "zhong a wen", "zhongawen"),
            ("かな", "ka na", "kana"),
            ("😀", "😀", "😀"),
        ] {
            assert_eq!(Transform::ROMANIZE.apply(text), spaced);
            assert_eq!(Transform::ROMANIZE_COMPACT.apply(text), plain);
        }
    }

    #[test]
    fn non_ascii_delete_matches_scalar() {
        for text in ["a!中é\0b", "😀，臺灣", "中文", "\0é!"] {
            assert_eq!(transform(text, &DELETE), scalar_transform(text, &DELETE));
        }
    }

    #[test]
    fn edits_match_scalar_reference_at_block_edges() {
        for stage in [
            &VARIANT,
            &DELETE,
            &NORMALIZE,
            &ROMANIZE,
            &ROMANIZE_COMPACT,
            &EMOJI,
        ] {
            for left in [0, 1, 63, 64, 65, 127, 128, 129] {
                for right in [0, 1, 63, 64, 65, 127, 128, 129] {
                    for text in [
                        format!("{}臺中，🔥éＡß{}", "a".repeat(left), "Z".repeat(right)),
                        format!("{}A臺中，🔥éＡßB{}", "a".repeat(left), "z".repeat(right)),
                    ] {
                        let expected: Vec<_> = text
                            .char_indices()
                            .filter_map(|(start, ch)| {
                                stage
                                    .replacement(ch)
                                    .map(|value| (start, start + ch.len_utf8(), value))
                            })
                            .collect();
                        assert_eq!(edits(&text, stage).collect::<Vec<_>>(), expected);
                        assert_eq!(transform(&text, stage), scalar_transform(&text, stage));
                    }
                }
            }
        }
    }

    #[test]
    fn generated_mask_matches_every_mapping() {
        for (stage, flag) in [
            (&VARIANT, Transform::VARIANT),
            (&DELETE, Transform::DELETE),
            (&NORMALIZE, Transform::NORMALIZE),
            (&ROMANIZE, Transform::ROMANIZE),
            (&ROMANIZE_COMPACT, Transform::ROMANIZE_COMPACT),
            (&EMOJI, Transform::EMOJI),
            (&DIACRITIC, Transform::DIACRITIC),
            (&CONFUSABLE, Transform::CONFUSABLE),
            (&DIGIT, Transform::DIGIT),
        ] {
            assert_eq!(stage.bit, flag.bits());
            let mut mapped = String::new();
            for code in 0..=0x10ffff {
                let Some(ch) = char::from_u32(code as u32) else {
                    continue;
                };
                let expected = stage.lookup_safe(code);
                if let Some(mask) = BMP_MASK.get(code) {
                    assert_eq!(
                        u16::from_le_bytes(*mask) & stage.bit != 0,
                        expected.is_some()
                    );
                }
                assert_eq!(stage.replacement(ch), expected);
                if expected.is_some() {
                    mapped.push(ch);
                }
            }
            assert_eq!(transform(&mapped, stage), scalar_transform(&mapped, stage));
        }
    }
}
