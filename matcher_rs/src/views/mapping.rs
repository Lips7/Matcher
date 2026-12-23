pub(crate) mod required;
pub(crate) mod shift;
mod stream;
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
    deletes: bool,
    pub(super) flag: Transform,
    top: &'static [[u8; 2]],
    pages: &'static [[u8; 2]],
    offsets: &'static [[u8; 4]],
    values: &'static str,
}

macro_rules! mapping {
    ($name:literal, $flag:expr) => {
        Mapping::new(
            $flag,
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

pub(super) static VARIANT: Mapping = mapping!("variant", Transform::VARIANT);
pub(super) static DELETE: Mapping = mapping!("delete", Transform::DELETE);
pub(super) static NORMALIZE: Mapping = mapping!("normalize", Transform::NORMALIZE);
pub(crate) const NORMALIZE_NONEMPTY: bool = !NORMALIZE.deletes;
pub(super) static ROMANIZE: Mapping = mapping!("romanize", Transform::ROMANIZE);

// A final variant fold cannot join, create or split ASCII runs.
pub(crate) const VARIANT_PRESERVES_ASCII_RUNS: bool = {
    let mut i = u32::from_le_bytes(VARIANT.offsets[VARIANT.offsets.len() - 1]) as usize;
    while i > 0 && !VARIANT.values.as_bytes()[i - 1].is_ascii() {
        i -= 1;
    }
    !VARIANT.ascii_keys && !VARIANT.deletes && i == 0
};

// Generated names are separated by spaces. If none can contain a term,
// only a deleted scalar can create a new match between raw ASCII runs.
pub(crate) fn emoji_inert(pipeline: Transform, words: &[&str]) -> bool {
    static SAFE_VARIANTS: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        VARIANT_PRESERVES_ASCII_RUNS && !emoji_deletion(VARIANT.values)
    });
    !EMOJI.ascii_keys
        && pipeline.contains(Transform::EMOJI)
        && pipeline
            .without(Transform::EMOJI | Transform::VARIANT)
            .is_empty()
        && words.len() <= 64
        && words.iter().all(|w| {
            w.is_ascii()
                && !w.contains(' ')
                && memchr::memmem::find(EMOJI.values.as_bytes(), w.as_bytes()).is_none()
        })
        && (!pipeline.contains(Transform::VARIANT) || *SAFE_VARIANTS)
}

pub(crate) fn emoji_deletion(text: &str) -> bool {
    // Search third bytes. Skipping two bytes makes each returned offset
    // the potential scalar start, which may still be inside another scalar.
    const PROBES: &[u8] = include!(concat!(env!("OUT_DIR"), "/emoji.delete_probes.rs"));
    let deletes = |c| EMOJI.lookup(c) == Some("");
    if let &[a, b, c] = PROBES {
        memchr::memchr3_iter(a, b, c, text.as_bytes().get(2..).unwrap_or_default())
            .any(|at| text.is_char_boundary(at) && deletes(text[at..].chars().next().unwrap()))
    } else {
        text.chars().any(deletes)
    }
}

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
        let mut masks = vec![0u64; ROMANIZE.offsets.len()];
        for (pattern, word) in words.iter().enumerate() {
            for id in token_ids(word) {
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
        let (left, right) = if text.is_ascii() {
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

pub(super) static ROMANIZE_COMPACT: Mapping = Mapping {
    flag: Transform::ROMANIZE_COMPACT,
    policy: MappingPolicy::Compact,
    ..ROMANIZE
};
pub(super) static EMOJI: Mapping = mapping!("emoji", Transform::EMOJI);

pub(super) static DIACRITIC: Mapping = mapping!("diacritic", Transform::DIACRITIC);
// Only drop combining marks before tokenization. The full stage also
// folds Latin letters in generated names, e.g. piñata.
pub(super) static COMBINING_MARKS: Mapping = Mapping {
    policy: MappingPolicy::DeletionsOnly,
    ..DIACRITIC
};
pub(super) static CONFUSABLE: Mapping = mapping!("confusable", Transform::CONFUSABLE);
pub(super) static DIGIT: Mapping = mapping!("digit", Transform::DIGIT);
// Strip invisible modifiers before deciding where syllables meet. Emoji
// names are still rendered by the final stage.
pub(super) static ROMANIZE_WITH_EMOJI: Mapping = Mapping {
    policy: MappingPolicy::StripEmojiModifiers,
    deletes: true,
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

// Scalar folds and projected edits consume the same ordered mappings.
pub(super) fn fold_into(
    text: &str,
    output: &mut String,
    stages: impl Iterator<Item = &'static Mapping> + Clone,
) {
    let mut cursor = 0;
    for (offset, ch) in text.char_indices() {
        let mask = scalar_mask(ch);
        let mut rest = stages.clone();
        while let Some(stage) = rest.next() {
            if stage.flag.bits() & mask != 0
                && let Some(value) = stage.replacement(ch)
            {
                output.push_str(&text[cursor..offset]);
                fold_into(value, output, rest);
                cursor = offset + ch.len_utf8();
                break;
            }
        }
    }
    output.push_str(&text[cursor..]);
}

pub(super) fn may_change_ascii(text: &str, bits: u16) -> bool {
    text.bytes()
        .any(|byte| u16::from_le_bytes(BMP_MASK[byte as usize]) & bits != 0)
}

impl Mapping {
    // All indices and string boundaries used by lookup are validated here.
    const fn new(
        flag: Transform,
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
        let mut deletes = false;
        while i < offsets.len() {
            let offset = u32::from_le_bytes(offsets[i]) as usize;
            assert!(offset >= previous && values.is_char_boundary(offset));
            deletes |= i > 0 && offset == previous;
            previous = offset;
            i += 1;
        }
        // A nonempty replacement begins at or before previous - 1.
        assert!(values.is_empty() || previous + 7 <= values.len());
        Self {
            flag,
            ascii_keys,
            policy: MappingPolicy::Ordinary,
            deletes,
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
            if u16::from_le_bytes(BMP_MASK[code]) & self.flag.bits() == 0 {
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
    fn value_id(&self, ch: char) -> usize {
        let code = ch as usize;
        // SAFETY: lookup is called only with a char's code point. The
        // constructor validates the page and ID indices and the ordered
        // UTF-8 boundaries of every offset.
        unsafe {
            let page = u16::from_le_bytes(*self.top.get_unchecked(code >> 8)) as usize;
            u16::from_le_bytes(*self.pages.get_unchecked((page << 8) | (code & 255))) as usize
        }
    }

    #[inline]
    fn lookup(&self, ch: char) -> Option<&'static str> {
        let id = self.value_id(ch);
        // SAFETY: the constructor validates all IDs and their UTF-8 boundaries.
        unsafe {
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
        self.flag.spaced()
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
                // Only a deletion can hide the next source separator.
                let tail = &text[end..];
                let trim = if stage.deletes {
                    matches!(
                        tail.chars().find(|&ch| stage.replacement(ch) != Some("")),
                        None | Some(' ')
                    )
                } else {
                    tail.is_empty() || tail.starts_with(' ')
                };
                if trim {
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
    let expanding = stage
        .flag
        .intersects(Transform::ROMANIZE | Transform::ROMANIZE_COMPACT);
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
    ascii_delete_with::<false, _>(text, stage, || (buffer.take(text.len()), ()), |_, _, _| {})
        .map(|(output, ())| output)
}

// Report retained runs in input coordinates when the caller needs offsets.
// Allocate only after finding an edit, preserving the no-change fast path.
pub(super) fn ascii_delete_with<const RUNS: bool, T>(
    text: &str,
    stage: &'static Mapping,
    take: impl FnOnce() -> (String, T),
    mut keep_run: impl FnMut(&mut T, usize, usize),
) -> Option<(String, T)> {
    assert!(text.is_ascii() && stage.values.is_empty());
    let keep = |byte: u8| u16::from_le_bytes(BMP_MASK[usize::from(byte)]) & stage.flag.bits() == 0;
    let first = text.bytes().position(|byte| !keep(byte))?;
    let (output, mut state) = take();
    let mut bytes = output.into_bytes();
    bytes.clear();
    bytes.reserve(text.len());
    bytes.extend_from_slice(&text.as_bytes()[..first]);
    if RUNS && first != 0 {
        keep_run(&mut state, 0, first);
    }
    let mut written = first;
    let rest = &text.as_bytes()[first + 1..];
    let offset = first + 1;
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    let (rest, offset) =
        if DELETE_KEEPS_ASCII_ALNUM && text.len() >= 128 && stage.flag == Transform::DELETE {
            let (blocks, tail) = rest.as_chunks::<8>();
            // SAFETY: the allocation covers the input length, and the helper
            // writes at most eight bytes per input block.
            written += unsafe {
                super::ascii::delete_neon::<RUNS>(
                    blocks,
                    bytes.as_mut_ptr().add(written),
                    |start, end| {
                        keep_run(&mut state, offset + start, offset + end);
                    },
                )
            };
            (tail, offset + blocks.len() * 8)
        } else {
            (rest, offset)
        };
    let mut run_start = None;
    for (index, &byte) in rest.iter().enumerate() {
        let retained = keep(byte);
        // SAFETY: capacity covers the input, and written never exceeds
        // the number of processed bytes.
        unsafe { bytes.as_mut_ptr().add(written).write(byte) }
        written += usize::from(retained);
        if RUNS {
            if retained {
                run_start.get_or_insert(offset + index);
            } else if let Some(start) = run_start.take() {
                keep_run(&mut state, start, offset + index);
            }
        }
    }
    if RUNS && let Some(start) = run_start {
        keep_run(&mut state, start, offset + rest.len());
    }
    // SAFETY: all retained ASCII bytes have been initialized without gaps.
    unsafe {
        bytes.set_len(written);
        Some((String::from_utf8_unchecked(bytes), state))
    }
}

// The vector classifier is valid only for the current ASCII DELETE map.
// If the generated data changes, use the scalar implementation.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
const DELETE_KEEPS_ASCII_ALNUM: bool = {
    let mut valid = true;
    let mut i = 0;
    while i < 128 {
        let alnum = (i as u8).is_ascii_alphanumeric();
        let deleted = u16::from_le_bytes(BMP_MASK[i]) & Transform::DELETE.bits() != 0;
        valid = valid && deleted != alnum;
        i += 1;
    }
    valid
};

#[cfg(test)]
#[path = "../../tests/unit/views/mapping.rs"]
mod tests;
