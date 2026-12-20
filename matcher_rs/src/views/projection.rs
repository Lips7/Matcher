use std::{borrow::Cow, ops::Range};

use super::{
    ProcessType, TextBuffer,
    buffer::CACHE_BYTES,
    mapping::{
        Mapping, NORMALIZE, NORMALIZE_ASCII_LOWERCASE_ONLY, ROMANIZE, ROMANIZE_CHAR, Replacement,
        projected_edits,
    },
};

const CACHE_SPANS: usize = 4_096;

/// The source projection is identity while spans is empty. Replacement spans
/// are constant, while copied spans retain a byte-for-byte displacement.
pub(crate) struct Projected<'a> {
    pub text: Cow<'a, str>,
    spans: Vec<Span>,
}

#[derive(Default)]
pub(crate) struct ProjectionBuffer {
    pub(crate) text: TextBuffer,
    spans: Vec<Span>,
    spare: Vec<Span>,
}

impl ProjectionBuffer {
    fn take(&mut self, capacity: usize, stage: &Mapping) -> (String, Vec<Span>) {
        let mut spans = if capacity <= CACHE_BYTES {
            std::mem::take(if self.spans.capacity() != 0 {
                &mut self.spans
            } else {
                &mut self.spare
            })
        } else {
            Vec::new()
        };
        // Dense romanization usually produces one span per Han scalar.
        let extra = if std::ptr::eq(stage, &ROMANIZE) || std::ptr::eq(stage, &ROMANIZE_CHAR) {
            spans.reserve(capacity.div_ceil(3).min(CACHE_SPANS));
            capacity.min(16_384)
        } else {
            0
        };
        (self.text.take(capacity + extra), spans)
    }
}

struct Span {
    view_end: usize,
    origin_start: usize,
    width: usize,
    copied: bool,
}

impl Span {
    // Successive edits and copied ranges visit source spans in order.
    fn advance<'a>(source: &mut &'a [Self], at: usize) -> &'a Self {
        while source[0].view_end <= at {
            *source = &source[1..];
        }
        &source[0]
    }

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
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            text: Cow::Borrowed(text),
            spans: Vec::new(),
        }
    }

    /// Continue a one-stage projection from a source prefix after a bounded
    /// probe misses, without transforming the prefix twice.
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
            && let Some(uppercase) = super::ascii::ascii_uppercase(suffix)
        {
            let start = self.text.len();
            self.append_identity_suffix(original, source_offset, unchanged_prefix);
            if uppercase {
                self.text.to_mut()[start..].make_ascii_lowercase();
            }
            return;
        }
        if !stage.ascii_keys && suffix.is_ascii() {
            self.append_identity_suffix(original, source_offset, unchanged_prefix);
            return;
        }
        let mut changes = projected_edits(suffix, stage);
        let Some(first) = changes.next() else {
            self.append_identity_suffix(original, source_offset, unchanged_prefix);
            return;
        };

        let output = self.text.to_mut();
        output.reserve(suffix.len());
        append_edits(
            &mut self.spans,
            output,
            suffix,
            source_offset,
            std::iter::once(first).chain(changes),
        );
    }

    fn append_identity_suffix(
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
        let suffix = &original[source_offset..];
        if self.spans.is_empty() && self.text.len() == source_offset {
            self.text.to_mut().push_str(suffix);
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

    /// Apply the remaining stages while retaining source coordinates.
    pub(crate) fn then(
        &self,
        pipeline: ProcessType,
        buffer: &mut ProjectionBuffer,
    ) -> Option<Self> {
        let mut result: Option<Self> = None;
        for stage in pipeline.stages() {
            let Some(next) = result
                .as_ref()
                .unwrap_or(self)
                .transform_with(stage, buffer)
            else {
                continue;
            };
            if let Some(previous) = result.replace(next) {
                previous.recycle(buffer);
            }
        }
        result
    }

    /// Keep bounded allocations for the next full positional projection.
    pub(crate) fn recycle(self, buffer: &mut ProjectionBuffer) {
        buffer.text.recycle(self.text);
        let mut spans = self.spans;
        let dest = if buffer.spans.capacity() != 0 {
            &mut buffer.spare
        } else {
            &mut buffer.spans
        };
        if spans.capacity() > dest.capacity() && spans.capacity() <= CACHE_SPANS {
            spans.clear();
            *dest = spans;
        }
    }

    /// Whether view offsets already refer to the same source bytes.
    pub(crate) fn has_identity_offsets(&self) -> bool {
        self.spans.is_empty()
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

    #[cfg(test)]
    pub(super) fn transform(&self, stage: &'static Mapping) -> Option<Self> {
        self.transform_with(stage, &mut ProjectionBuffer::default())
    }

    pub(super) fn transform_with(
        &self,
        stage: &'static Mapping,
        buffer: &mut ProjectionBuffer,
    ) -> Option<Self> {
        if std::ptr::eq(stage, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && self.spans.is_empty()
            && let Some(uppercase) = super::ascii::ascii_uppercase(&self.text)
        {
            if !uppercase {
                return None;
            }
            let output = buffer.text.lowercase(&self.text);
            return Some(Self {
                text: Cow::Owned(output),
                spans: Vec::new(),
            });
        }
        if !stage.ascii_keys && self.text.is_ascii() {
            return None;
        }
        if self.spans.is_empty() {
            return self.transform_identity(stage, buffer);
        }
        let mut changes = projected_edits(&self.text, stage);
        let first = changes.next()?;
        let (mut output, mut spans) = buffer.take(self.text.len(), stage);
        let mut source = self.spans.as_slice();
        let mut cursor = 0;
        for (start, end, value) in std::iter::once(first).chain(changes) {
            self.copy(&mut source, cursor..start, &mut output, &mut spans);
            if !value.as_str().is_empty() {
                value.append(&mut output);
                // Both edits and span boundaries align to complete scalars.
                let span = Span::advance(&mut source, start);
                debug_assert!(end <= span.view_end);
                let origin = span.start(start)..span.end(end);
                spans.push(Span {
                    view_end: output.len(),
                    origin_start: origin.start,
                    width: origin.len(),
                    copied: false,
                });
            }
            cursor = end;
        }
        self.copy(
            &mut source,
            cursor..self.text.len(),
            &mut output,
            &mut spans,
        );
        Some(Self {
            text: Cow::Owned(output),
            spans,
        })
    }

    // Source offsets are direct while the input projection is identity. Dense
    // expansions can record them without searching or copying previous spans.
    fn transform_identity(
        &self,
        stage: &'static Mapping,
        buffer: &mut ProjectionBuffer,
    ) -> Option<Self> {
        let mut changes = projected_edits(&self.text, stage);
        let first = changes.next()?;
        let (mut output, mut spans) = buffer.take(self.text.len(), stage);
        append_edits(
            &mut spans,
            &mut output,
            &self.text,
            0,
            std::iter::once(first).chain(changes),
        );
        Some(Self {
            text: Cow::Owned(output),
            spans,
        })
    }

    fn copy(
        &self,
        source: &mut &[Span],
        range: Range<usize>,
        output: &mut String,
        spans: &mut Vec<Span>,
    ) {
        if range.is_empty() {
            return;
        }
        let offset = output.len();
        output.push_str(&self.text[range.clone()]);
        let mut start = range.start;
        loop {
            let span = Span::advance(source, start);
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

// Append edits whose input coordinates refer directly to the source. An
// identity prefix can absorb replacements of one scalar with one scalar of
// the same byte width until the first change in coordinate mapping.
fn append_edits(
    spans: &mut Vec<Span>,
    output: &mut String,
    source: &str,
    source_offset: usize,
    changes: impl Iterator<Item = (usize, usize, Replacement)>,
) {
    let mut identity = spans.is_empty() && output.len() == source_offset;
    debug_assert!(identity || !spans.is_empty() || output.is_empty());
    let mut cursor = 0;
    for (start, end, value) in changes {
        let width = end - start;
        // For a multibyte UTF-8 scalar, leading ones in the first byte give its
        // width.
        if identity
            && value.as_str().len() == width
            && (width == 1 || value.as_str().as_bytes()[0].leading_ones() as usize == width)
        {
            output.push_str(&source[cursor..start]);
            output.push_str(value.as_str());
        } else {
            if identity {
                output.push_str(&source[cursor..start]);
                if !output.is_empty() {
                    let width = output.len();
                    spans.push(Span {
                        view_end: width,
                        origin_start: 0,
                        width,
                        copied: true,
                    });
                }
                identity = false;
            } else {
                append_source_span(spans, output, source, cursor..start, source_offset);
            }
            if !value.as_str().is_empty() {
                value.append(output);
                spans.push(Span {
                    view_end: output.len(),
                    origin_start: source_offset + start,
                    width,
                    copied: false,
                });
            }
        }
        cursor = end;
    }
    if identity {
        output.push_str(&source[cursor..]);
    } else {
        append_source_span(spans, output, source, cursor..source.len(), source_offset);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composed_spans_track_copies_and_partial_syllables_across_deletions() {
        let pipeline = ProcessType::DELETE | ProcessType::ROMANIZE_CHAR;
        let view = pipeline.projected("a!!中-b国c");
        assert_eq!(view.text, "azhongbguoc");
        assert_eq!(view.original(2..4), 3..6);
        assert_eq!(view.original(5..8), 3..11);
        assert_eq!(view.original(6..7), 7..8);
        assert_eq!(view.original(10..11), 11..12);
    }

    #[test]
    fn romanize_dense_spans_preserve_source_ranges() {
        let pieces: Vec<_> = std::iter::once("🙂")
            .chain(["a", "中", "b", "国", "c", "文", "d", "字"].repeat(6))
            .collect();
        let source = pieces.concat();
        for pipeline in [ProcessType::ROMANIZE, ProcessType::ROMANIZE_CHAR] {
            let view = pipeline.projected(&source);
            assert!(view.spans.len() > 16);
            let mut expected = String::new();
            let mut ranges = Vec::new();
            let mut source_start = 0;
            for piece in &pieces {
                let transformed = super::super::text_process(pipeline, piece);
                assert!(!transformed.is_empty());
                let view_start = expected.len();
                expected.push_str(&transformed);
                let source_end = source_start + piece.len();
                ranges.push((view_start..expected.len(), source_start..source_end));
                source_start = source_end;
            }
            assert_eq!(view.text, expected);
            for (projected, original) in &ranges {
                assert_eq!(view.original(projected.clone()), *original);
            }
            for (first, last) in [(0, 1), (1, 24), (23, 25), (25, 48)] {
                assert_eq!(
                    view.original(ranges[first].0.start..ranges[last].0.end),
                    ranges[first].1.start..ranges[last].1.end
                );
            }
        }
    }

    #[test]
    fn resume_preserves_equal_width_scalars_and_tracks_deletions_and_expansions() {
        for (original, offset, pipeline) in [
            ("臺臺臺臺", 6, ProcessType::VARIANT_NORM),
            ("~~x~y", 2, ProcessType::DELETE),
            ("ΣΣﬃz", 4, ProcessType::NORMALIZE),
        ] {
            let prefix = Projected::new(&original[..offset]);
            let stage = pipeline.stages().next().unwrap();
            let mut resumed = prefix.transform(stage).unwrap_or(prefix);
            resumed.resume_one_stage(pipeline, original, offset);
            let full = pipeline.projected(original);
            assert_eq!(resumed.text, full.text);
            assert_eq!(resumed.has_identity_offsets(), full.has_identity_offsets());
            for start in 0..resumed.text.len() {
                for end in start + 1..=resumed.text.len() {
                    assert_eq!(resumed.original(start..end), full.original(start..end));
                }
            }
        }
    }

    #[test]
    fn resume_normalize_keeps_ascii_suffix_compact() {
        for (original, offset) in [("abcDE", 3), ("ABcDE", 3), ("AﬃBC", 4), ("ＡbCD", 4)] {
            let prefix = Projected::new(&original[..offset]);
            let mut resumed = prefix.transform(&NORMALIZE).unwrap_or(prefix);
            let prefix_spans = resumed.spans.len();
            resumed.resume_one_stage(ProcessType::NORMALIZE, original, offset);
            let full = ProcessType::NORMALIZE.projected(original);
            assert_eq!(resumed.text, full.text);
            if prefix_spans == 0 {
                assert!(resumed.has_identity_offsets());
            } else {
                assert_eq!(resumed.spans.len(), prefix_spans + 1);
                assert!(resumed.spans.last().unwrap().copied);
            }
            for start in 0..resumed.text.len() {
                for end in start + 1..=resumed.text.len() {
                    assert_eq!(resumed.original(start..end), full.original(start..end));
                }
            }
        }

        let original = "abcdef";
        let mut prefix = Projected::new(&original[..3]);
        prefix.resume_one_stage(ProcessType::NORMALIZE, original, 3);
        assert!(matches!(prefix.text, Cow::Borrowed(_)));
        assert!(prefix.has_identity_offsets());
    }

    #[test]
    fn cached_projections_preserve_ranges_and_bound_storage() {
        let pipeline = ProcessType::VARIANT_NORM | ProcessType::DELETE | ProcessType::NORMALIZE;
        let small = "㑮~臺ＡＢＣ😀".repeat(8);
        let large = "㑮~臺ＡＢＣ😀".repeat(2048);
        assert!(large.len() > CACHE_BYTES);
        let mut buffer = ProjectionBuffer::default();
        for text in [
            small.as_str(),
            large.as_str(),
            "unchanged",
            "",
            "~~~",
            &small,
        ] {
            for pipeline in [pipeline, ProcessType::DELETE, ProcessType::NORMALIZE] {
                let fresh = pipeline.projected(text);
                let cached = pipeline.projected_with(text, &mut buffer);
                assert_eq!(cached.text, fresh.text);
                let boundaries: Vec<_> = cached
                    .text
                    .char_indices()
                    .map(|(offset, _)| offset)
                    .chain(std::iter::once(cached.text.len()))
                    .collect();
                for (i, &start) in boundaries.iter().enumerate().step_by(31) {
                    if let Some(&end) = boundaries.get(i + 1) {
                        assert_eq!(cached.original(start..end), fresh.original(start..end));
                    }
                }
                cached.recycle(&mut buffer);
                for text in [&buffer.text.primary, &buffer.text.spare] {
                    assert!(text.is_empty() && text.capacity() <= CACHE_BYTES);
                }
                for spans in [&buffer.spans, &buffer.spare] {
                    assert!(spans.is_empty() && spans.capacity() <= CACHE_SPANS);
                }
            }
        }
        let capacities = |buffer: &ProjectionBuffer| {
            (
                buffer.text.primary.capacity(),
                buffer.text.spare.capacity(),
                buffer.spans.capacity(),
                buffer.spare.capacity(),
            )
        };
        let retained = capacities(&buffer);
        let _ = buffer.take(CACHE_BYTES + 1, &ROMANIZE);
        assert_eq!(capacities(&buffer), retained);
    }
}
