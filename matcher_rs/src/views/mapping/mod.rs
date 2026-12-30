#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
mod aligned;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(super) use aligned::normalize;
mod compact;
pub(super) use compact::compact_edits;
pub(crate) use compact::{delete_covers, deleted_marks};
mod romanize;
pub(crate) use romanize::{RomanizedToken, RomanizedTokens, romanization_preserves};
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
    // Contextual mappings may also consume keys from a second stage.
    keys: Transform,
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

pub(super) static ROMANIZE_COMPACT: Mapping = Mapping {
    flag: Transform::ROMANIZE_COMPACT,
    keys: Transform::ROMANIZE_COMPACT,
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
    keys: Transform::ROMANIZE.union(Transform::EMOJI),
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
// One direct membership test for every Rust char, including supplementary
// characters. Empty planes occupy read-only space and need no initialization.
static SCALAR_MASK: &[[u8; 2]] =
    include_bytes!(concat!(env!("OUT_DIR"), "/transform_scalar_mask.bin"))
        .as_chunks::<2>()
        .0;

// On ASCII input only deletion and case folding can act, and both
// preserve ASCII. Recheck this proof whenever the generated maps change.
pub(crate) const ASCII_STAGES: Transform = {
    let mut bits = 0;
    let mut i = 0;
    while i < 128 {
        let edits = u16::from_le_bytes(SCALAR_MASK[i]);
        // No deleted ASCII byte also has an ordinary replacement.
        assert!(edits.count_ones() <= 1);
        bits |= edits;
        i += 1;
    }
    assert!(bits == Transform::DELETE.union(Transform::NORMALIZE).bits());
    assert!(DELETE.values.is_empty() && NORMALIZE_ASCII_LOWERCASE_ONLY);
    Transform(bits)
};

pub(super) fn change_mask(text: &str) -> u16 {
    text.chars().fold(0, |bits, ch| bits | scalar_mask(ch))
}

fn scalar_mask(ch: char) -> u16 {
    u16::from_le_bytes(SCALAR_MASK[ch as usize])
}

#[cfg(any(
    target_arch = "x86",
    target_arch = "x86_64",
    all(target_arch = "aarch64", target_feature = "neon")
))]
mod prefix;

// Keep all untested scalars, including those beyond a dense block.
#[inline(always)]
fn untested(text: &str, _bits: u16) -> &str {
    #[cfg(any(
        target_arch = "x86",
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    ))]
    if text.len() >= 128 && _bits.is_power_of_two() {
        return prefix::untested(text, _bits);
    }
    text
}

pub(crate) fn is_normalization_key(ch: char) -> bool {
    scalar_mask(ch) & Transform::NORMALIZE.bits() != 0
}

pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    changed_suffix(text, bits).is_some()
}

// Iterate occupied normalization pages in scalar order. The membership
// filter in the prefix index only needs to visit these keys at build time.
pub(crate) fn normalization_keys() -> impl Iterator<Item = (char, &'static str)> {
    NORMALIZE
        .top
        .iter()
        .enumerate()
        .filter(|&(_, page)| *page != [0; 2])
        .flat_map(|(page, _)| page * 256..page * 256 + 256)
        .filter_map(|code| {
            let ch = char::from_u32(code as u32)?;
            Some((ch, NORMALIZE.lookup(ch)?))
        })
}

pub(super) fn changed_suffix(text: &str, bits: u16) -> Option<&str> {
    let text = untested(text, bits);
    let mut rest = text;
    if bits & ASCII_STAGES.bits() == 0 {
        // For transforms that leave all ASCII untouched, only 11xxxxxx
        // bytes can begin a key. Decode across word boundaries in the
        // original string, then skip any already visited continuation.
        let mut offset = 0;
        for bytes in text.as_bytes().as_chunks::<8>().0 {
            let word = u64::from_le_bytes(*bytes);
            let leads = word & (word << 1) & 0x8080_8080_8080_8080;
            if leads != 0 {
                if !leads.is_power_of_two() {
                    break;
                }
                let i = offset + leads.trailing_zeros() as usize / 8;
                if scalar_mask(text[i..].chars().next().unwrap()) & bits != 0 {
                    return Some(&text[i..]);
                }
            }
            offset += 8;
        }
        rest = &text[text.ceil_char_boundary(offset)..];
    }
    let mut chars = rest.chars();
    loop {
        let suffix = chars.as_str();
        if scalar_mask(chars.next()?) & bits != 0 {
            return Some(suffix);
        }
    }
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
        .any(|byte| u16::from_le_bytes(SCALAR_MASK[byte as usize]) & bits != 0)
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
            keys: flag,
            ascii_keys,
            policy: MappingPolicy::Ordinary,
            deletes,
            top,
            pages,
            offsets,
            values,
        }
    }

    // Preserve the membership test in the scalar walk. Only a mapped
    // scalar needs the policy and variable-length replacement tables.
    #[inline(always)]
    pub(super) fn replacement(&self, ch: char) -> Option<&'static str> {
        if scalar_mask(ch) & self.keys.bits() == 0 {
            return None;
        }
        self.mapped(ch)
    }

    fn mapped(&self, ch: char) -> Option<&'static str> {
        match self.policy {
            MappingPolicy::DeletionsOnly => return self.lookup(ch).filter(|v| v.is_empty()),
            MappingPolicy::PreserveEmoji if EMOJI.lookup(ch).is_some() => return None,
            MappingPolicy::StripEmojiModifiers => {
                if EMOJI.lookup(ch) == Some("") {
                    return Some("");
                }
                if scalar_mask(ch) & self.flag.bits() == 0 {
                    return None;
                }
            }
            _ => {}
        }
        if self.values.is_empty() {
            return Some("");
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

// The folded index requires NORMALIZE_ASCII_FOLD_SAFE. ASCII changes
// preserve offsets, and lowercasing the finished string cannot change
// any non-ASCII key's replacement. Locate only those keys here.
pub(super) fn folded_edits(text: &str) -> impl Iterator<Item = (usize, usize, Replacement)> {
    // folded_parts already identified the first scalar. Space subsequent
    // probes at least one full block apart to bound work on dense edits.
    let mut chars = text.chars();
    let mut probe = 1;
    std::iter::from_fn(move || {
        loop {
            let offset = text.len() - chars.as_str().len();
            if offset >= probe {
                let suffix = changed_suffix(chars.as_str(), super::flags::NON_ASCII_NORMALIZE_KEY)?;
                chars = suffix.chars();
                probe = offset + 64;
            }
            let ch = chars.next()?;
            if !ch.is_ascii()
                && let Some(value) = NORMALIZE.replacement(ch)
            {
                let end = text.len() - chars.as_str().len();
                let edit = Replacement {
                    value,
                    stage: &NORMALIZE,
                };
                return Some((end - ch.len_utf8(), end, edit));
            }
        }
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
    let rest = untested(&text[left..right], stage.keys.bits());
    let left = right - rest.len();
    rest.char_indices().filter_map(move |(start, ch)| {
        let start = left + start;
        stage
            .replacement(ch)
            .map(|value| (start, start + ch.len_utf8(), value))
    })
}

impl Mapping {
    // The caller has found the first edit. If it lowercases an ASCII
    // letter, only a later non-ASCII key can require the full mapping.
    pub(super) fn only_ascii_edits(&self, text: &str, start: usize, end: usize) -> bool {
        std::ptr::eq(self, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && end - start == 1
            && text.len() - end >= 128
            && !may_change(&text[end..], super::flags::NON_ASCII_NORMALIZE_KEY)
    }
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
    // each scalar is one byte and the scalar mask gives the same membership.
    if stage.values.is_empty() && text.is_ascii() {
        return ascii_delete(text, stage, buffer);
    }
    if !stage.ascii_keys && text.is_ascii() {
        return None;
    }
    let mut changes = contextual_edits(text, stage);
    let mut edit = changes.next()?;
    if stage.only_ascii_edits(text, edit.0, edit.1) {
        return Some(buffer.lowercase(text));
    }
    // Romanization often expands text. Reserve extra space within the cache
    // limit.
    let expanding = stage
        .flag
        .intersects(Transform::ROMANIZE | Transform::ROMANIZE_COMPACT);
    let capacity = if expanding && text.len() <= super::CACHE_BYTES / 2 {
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
    keep_run: impl FnMut(&mut T, usize, usize),
) -> Option<(String, T)> {
    assert!(stage.values.is_empty());
    let keep =
        |byte: u8| u16::from_le_bytes(SCALAR_MASK[usize::from(byte)]) & stage.flag.bits() == 0;
    let alnum = DELETE_KEEPS_ASCII_ALNUM && stage.flag == Transform::DELETE;
    super::ascii::compact::<RUNS, _>(text, keep, alnum, take, keep_run)
}

// The vector classifier is valid only for the current ASCII DELETE map.
// If the generated data changes, use the scalar implementation.
const DELETE_KEEPS_ASCII_ALNUM: bool = {
    let mut valid = true;
    let mut i = 0;
    while i < 128 {
        let alnum = (i as u8).is_ascii_alphanumeric();
        let deleted = u16::from_le_bytes(SCALAR_MASK[i]) & Transform::DELETE.bits() != 0;
        valid = valid && deleted != alnum;
        i += 1;
    }
    valid
};

#[cfg(test)]
#[path = "../../../tests/unit/views/mapping.rs"]
mod tests;
