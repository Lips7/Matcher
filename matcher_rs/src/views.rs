use std::{borrow::Cow, ops::Range};

use bitflags::bitflags;

bitflags! {
    /// Ordered Unicode transformations on a rule's eligible text.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ProcessType: u8 {
        const NONE = 0b00000001;
        const VARIANT_NORM = 0b00000010;
        const DELETE = 0b00000100;
        const NORMALIZE = 0b00001000;
        const ROMANIZE = 0b00010000;
        const ROMANIZE_CHAR = 0b00100000;
        const EMOJI_NORM = 0b01000000;
    }
}

impl ProcessType {
    pub(crate) fn canonical(self) -> Self {
        let steps = self - Self::NONE;
        if steps.is_empty() { Self::NONE } else { steps }
    }

    pub(crate) fn literal_pipeline(self) -> Self {
        (self - Self::DELETE).canonical()
    }

    fn stages(self) -> impl Iterator<Item = &'static Mapping> {
        self.iter().filter_map(|step| match step {
            Self::VARIANT_NORM => Some(&VARIANT),
            Self::DELETE => Some(&DELETE),
            Self::NORMALIZE => Some(&NORMALIZE),
            Self::ROMANIZE => Some(&ROMANIZE),
            Self::ROMANIZE_CHAR => Some(&ROMANIZE_CHAR),
            Self::EMOJI_NORM => Some(&EMOJI),
            _ => None,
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

    pub(crate) fn apply(self, input: &str) -> Cow<'_, str> {
        let mut text = Cow::Borrowed(input);
        for stage in self.stages() {
            if let Some(output) = transform(&text, stage) {
                text = Cow::Owned(output);
            }
        }
        text
    }

    pub(crate) fn projected(self, input: &str) -> Projected<'_> {
        let mut view = Projected {
            text: Cow::Borrowed(input),
            spans: Vec::new(),
        };
        for stage in self.stages() {
            if let Some(next) = view.transform(stage) {
                view = next;
            }
        }
        view
    }
}

struct Mapping {
    ascii_keys: bool,
    top: &'static [u8],
    pages: &'static [u8],
    offsets: &'static [u8],
    values: &'static str,
}

macro_rules! mapping {
    ($name:literal, $ascii:expr) => {
        Mapping {
            ascii_keys: $ascii,
            top: include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".top")),
            pages: include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".pages")),
            offsets: include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".offsets")),
            values: include_str!(concat!(env!("OUT_DIR"), "/", $name, ".values")),
        }
    };
}

static VARIANT: Mapping = mapping!("variant", false);
static DELETE: Mapping = mapping!("delete", true);
static NORMALIZE: Mapping = mapping!("normalize", true);
static ROMANIZE: Mapping = mapping!("romanize", false);
static ROMANIZE_CHAR: Mapping = mapping!("romanize_char", false);
static EMOJI: Mapping = mapping!("emoji", false);

include!(concat!(env!("OUT_DIR"), "/normalize_ascii_lowercase.rs"));

impl Mapping {
    #[inline]
    fn replacement(&self, ch: char) -> Option<&'static str> {
        let code = ch as usize;
        let page = read_u16(self.top, code >> 8);
        let id = read_u16(self.pages, (page << 8) | (code & 255));
        if id == 0 {
            return None;
        }
        Some(&self.values[read_u32(self.offsets, id - 1)..read_u32(self.offsets, id)])
    }
}

fn emit_composed_char(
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
fn read_u16(bytes: &[u8], i: usize) -> usize {
    let from = i * 2;
    u16::from_le_bytes([bytes[from], bytes[from + 1]]) as usize
}

#[inline]
fn read_u32(bytes: &[u8], i: usize) -> usize {
    let from = i * 4;
    u32::from_le_bytes([
        bytes[from],
        bytes[from + 1],
        bytes[from + 2],
        bytes[from + 3],
    ]) as usize
}

fn edits<'a>(
    text: &'a str,
    stage: &'static Mapping,
) -> impl Iterator<Item = (usize, usize, &'static str)> + 'a {
    text.char_indices().filter_map(move |(start, ch)| {
        stage
            .replacement(ch)
            .map(|value| (start, start + ch.len_utf8(), value))
    })
}

fn transform(text: &str, stage: &'static Mapping) -> Option<String> {
    if std::ptr::eq(stage, &NORMALIZE) && NORMALIZE_ASCII_LOWERCASE_ONLY && text.is_ascii() {
        return text
            .bytes()
            .any(|byte| byte.is_ascii_uppercase())
            .then(|| text.to_ascii_lowercase());
    }
    if !stage.ascii_keys && text.is_ascii() {
        return None;
    }
    let mut changes = edits(text, stage);
    let first = changes.next()?;
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    for (start, end, value) in std::iter::once(first).chain(changes) {
        output.push_str(&text[cursor..start]);
        output.push_str(value);
        cursor = end;
    }
    output.push_str(&text[cursor..]);
    Some(output)
}

/// The source projection is identity while spans is empty. Replacement spans
/// are constant, while copied spans retain a byte-for-byte displacement.
pub(crate) struct Projected<'a> {
    pub text: Cow<'a, str>,
    spans: Vec<Span>,
}

struct Span {
    view_end: usize,
    origin_start: usize,
    width: usize,
    copied: bool,
}

impl Span {
    fn start(&self, at: usize) -> usize {
        if self.copied {
            self.origin_start + at - (self.view_end - self.width)
        } else {
            self.origin_start
        }
    }

    fn end(&self, at: usize) -> usize {
        if self.copied {
            self.start(at)
        } else {
            self.origin_start + self.width
        }
    }
}

impl<'a> Projected<'a> {
    /// Continue a one-stage projection from a source prefix. This is used by
    /// the positional benchmark to avoid transforming the prefix twice after
    /// a bounded probe misses.
    pub(crate) fn resume_one_stage(
        &mut self,
        pipeline: ProcessType,
        original: &'a str,
        source_offset: usize,
    ) {
        let mut stages = pipeline.stages();
        let Some(stage) = stages.next() else {
            unreachable!("resuming requires one transform stage");
        };
        assert!(stages.next().is_none());

        let suffix = &original[source_offset..];
        let unchanged_prefix = self.spans.is_empty()
            && matches!(&self.text, Cow::Borrowed(prefix) if prefix.len() == source_offset);
        if std::ptr::eq(stage, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && suffix.is_ascii()
            && !suffix.bytes().any(|byte| byte.is_ascii_uppercase())
        {
            self.append_unchanged_suffix(original, source_offset, unchanged_prefix);
            return;
        }
        if !stage.ascii_keys && suffix.is_ascii() {
            self.append_unchanged_suffix(original, source_offset, unchanged_prefix);
            return;
        }
        let mut changes = edits(suffix, stage);
        let Some(first) = changes.next() else {
            self.append_unchanged_suffix(original, source_offset, unchanged_prefix);
            return;
        };

        if self.spans.is_empty() && !self.text.is_empty() {
            // An unmodified prefix has no spans yet. Record its identity
            // mapping before adding the transformed suffix.
            let width = self.text.len();
            self.spans.push(Span {
                view_end: width,
                origin_start: 0,
                width,
                copied: true,
            });
        }

        let output = self.text.to_mut();
        output.reserve(suffix.len());

        let mut cursor = 0;
        for (start, end, value) in std::iter::once(first).chain(changes) {
            append_source_span(
                &mut self.spans,
                output,
                suffix,
                cursor..start,
                source_offset,
            );
            if !value.is_empty() {
                output.push_str(value);
                self.spans.push(Span {
                    view_end: output.len(),
                    origin_start: source_offset + start,
                    width: end - start,
                    copied: false,
                });
            }
            cursor = end;
        }
        append_source_span(
            &mut self.spans,
            output,
            suffix,
            cursor..suffix.len(),
            source_offset,
        );
    }

    fn append_unchanged_suffix(
        &mut self,
        original: &'a str,
        source_offset: usize,
        unchanged_prefix: bool,
    ) {
        if unchanged_prefix {
            // Keep the exact full-view fast path when neither half changes.
            self.text = Cow::Borrowed(original);
            return;
        }
        if self.spans.is_empty() && !self.text.is_empty() {
            let width = self.text.len();
            self.spans.push(Span {
                view_end: width,
                origin_start: 0,
                width,
                copied: true,
            });
        }
        let suffix = &original[source_offset..];
        let output = self.text.to_mut();
        output.reserve(suffix.len());
        output.push_str(suffix);
        if !suffix.is_empty() {
            self.spans.push(Span {
                view_end: output.len(),
                origin_start: source_offset,
                width: suffix.len(),
                copied: true,
            });
        }
    }

    pub(crate) fn original(&self, range: Range<usize>) -> Range<usize> {
        if self.spans.is_empty() {
            return range;
        }
        let first = self
            .spans
            .partition_point(|span| span.view_end <= range.start);
        let last = self.spans.partition_point(|span| span.view_end < range.end);
        self.spans[first].start(range.start)..self.spans[last].end(range.end)
    }

    fn transform(&self, stage: &'static Mapping) -> Option<Self> {
        if std::ptr::eq(stage, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && self.text.is_ascii()
            && self.spans.is_empty()
        {
            if !self.text.bytes().any(|byte| byte.is_ascii_uppercase()) {
                return None;
            }
            let output = self.text.to_ascii_lowercase();
            let width = output.len();
            return Some(Self {
                text: Cow::Owned(output),
                spans: vec![Span {
                    view_end: width,
                    origin_start: 0,
                    width,
                    copied: true,
                }],
            });
        }
        if !stage.ascii_keys && self.text.is_ascii() {
            return None;
        }
        let mut changes = edits(&self.text, stage);
        let first = changes.next()?;
        let mut output = String::with_capacity(self.text.len());
        let mut spans = Vec::new();
        let mut cursor = 0;
        for (start, end, value) in std::iter::once(first).chain(changes) {
            self.copy(cursor..start, &mut output, &mut spans);
            if !value.is_empty() {
                output.push_str(value);
                let origin = self.original(start..end);
                spans.push(Span {
                    view_end: output.len(),
                    origin_start: origin.start,
                    width: origin.len(),
                    copied: false,
                });
            }
            cursor = end;
        }
        self.copy(cursor..self.text.len(), &mut output, &mut spans);
        Some(Self {
            text: Cow::Owned(output),
            spans,
        })
    }

    fn copy(&self, range: Range<usize>, output: &mut String, spans: &mut Vec<Span>) {
        if range.is_empty() {
            return;
        }
        let offset = output.len();
        output.push_str(&self.text[range.clone()]);
        if self.spans.is_empty() {
            spans.push(Span {
                view_end: output.len(),
                origin_start: range.start,
                width: range.len(),
                copied: true,
            });
            return;
        }
        let first = self
            .spans
            .partition_point(|span| span.view_end <= range.start);
        let mut start = range.start;
        for span in &self.spans[first..] {
            let end = span.view_end.min(range.end);
            let origin_start = span.start(start);
            spans.push(Span {
                view_end: offset + end - range.start,
                origin_start,
                width: span.end(end) - origin_start,
                copied: span.copied,
            });
            if end == range.end {
                break;
            }
            start = end;
        }
    }
}

fn append_source_span(
    spans: &mut Vec<Span>,
    output: &mut String,
    source: &str,
    range: Range<usize>,
    source_offset: usize,
) {
    if range.is_empty() {
        return;
    }
    output.push_str(&source[range.clone()]);
    spans.push(Span {
        view_end: output.len(),
        origin_start: source_offset + range.start,
        width: range.len(),
        copied: true,
    });
}
