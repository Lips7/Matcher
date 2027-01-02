use std::{borrow::Cow, ops::Range};

use super::{
    CACHE_BYTES, TextBuffer, Transform,
    mapping::{
        Mapping, NORMALIZE, NORMALIZE_ASCII_LOWERCASE_ONLY, ROMANIZE, ROMANIZE_COMPACT,
        Replacement, projected_edits,
    },
};

const CACHE_SPANS: usize = 4_096;

// The source projection is identity while spans is empty. Replacement spans
// are constant, while copied spans retain a byte-for-byte displacement.
pub(crate) struct Projected<'a> {
    pub text: Cow<'a, str>,
    spans: Vec<Span>,
}

#[derive(Default)]
pub(crate) struct ProjectionBuffer {
    pub(crate) text: TextBuffer,
    spans: Vec<Span>,
    spare: Vec<Span>,
    offsets: Vec<u16>,
}

impl ProjectionBuffer {
    // One u16 per retained ASCII byte gives constant-time source endpoints.
    // Larger inputs and width-changing edits still use the general span map.
    pub(crate) fn compact_offsets(
        &mut self,
        pipeline: Transform,
        text: &str,
    ) -> Option<(String, Vec<u16>)> {
        use super::mapping::{DELETE, ascii_delete_with};
        // ASCII_STAGES proves that all other stages are inert on this
        // input and on any retained, lowercased bytes.
        if !pipeline.contains(Transform::DELETE)
            || text.len() > usize::from(u16::MAX) + 1
            || !text.is_ascii()
        {
            return None;
        }
        let (mut flat, offsets) = ascii_delete_with::<true, _>(
            text,
            &DELETE,
            || {
                let mut offsets = std::mem::take(&mut self.offsets);
                offsets.reserve(text.len());
                (self.text.take(text.len()), offsets)
            },
            |offsets, start, end| offsets.extend((start..end).map(|at| at as u16)),
        )?;
        if pipeline.contains(Transform::NORMALIZE) {
            flat.make_ascii_lowercase();
        }
        Some((flat, offsets))
    }

    pub(crate) fn recycle_offsets(&mut self, flat: String, mut offsets: Vec<u16>) {
        self.text.recycle(Cow::Owned(flat));
        if offsets.capacity() <= CACHE_BYTES / size_of::<u16>() {
            offsets.clear();
            self.offsets = offsets;
        }
    }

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
        let extra = if std::ptr::eq(stage, &ROMANIZE) || std::ptr::eq(stage, &ROMANIZE_COMPACT) {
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

    // The index handles ASCII case on borrowed text. If a non-ASCII key
    // forces a projection, its position also proves that simple ASCII
    // lowercasing is sufficient for the entire preceding prefix.
    pub(crate) fn folded(text: &'a str, buffer: &mut ProjectionBuffer) -> Self {
        let Some((prefix, suffix)) = super::folded_parts(text) else {
            return Self::new(text);
        };
        let offset = prefix.len();
        let (mut output, mut spans) = buffer.take(text.len(), &NORMALIZE);
        output.push_str(prefix);
        append_edits(
            Transform::NONE,
            &mut spans,
            &mut output,
            suffix,
            offset,
            super::mapping::folded_edits(suffix),
        );
        output.make_ascii_lowercase();
        Self {
            text: Cow::Owned(output),
            spans,
        }
    }

    pub(crate) fn ascii_lowercase(text: &str, buffer: &mut ProjectionBuffer) -> Self {
        Self {
            text: Cow::Owned(buffer.text.lowercase(text)),
            spans: Vec::new(),
        }
    }

    pub(crate) fn aligned(
        text: &'a str,
        barrier: Option<u16>,
        buffer: &mut ProjectionBuffer,
    ) -> Option<Self> {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if NORMALIZE_ASCII_LOWERCASE_ONLY
            && std::is_x86_feature_detected!("avx512vbmi")
            && std::is_x86_feature_detected!("avx512bw")
            && std::is_x86_feature_detected!("avx512f")
        {
            // When ASCII never contributes to a match, the cheaper
            // existing non-ASCII check can avoid all projection work.
            if barrier.is_some_and(|bits| !super::may_change(text, bits)) {
                return Some(Self::new(text));
            }
            // SAFETY: all three vector features were checked above.
            let text = unsafe { super::mapping::normalize(text, &mut buffer.text) }?;
            return Some(Self {
                text,
                spans: Vec::new(),
            });
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        let _ = (text, barrier, buffer);
        None
    }

    pub(crate) fn compact_normalized(
        pipeline: Transform,
        text: &'a str,
        buffer: &mut ProjectionBuffer,
        covers: &mut bool,
    ) -> Self {
        let mut changes = super::mapping::compact_edits(pipeline, text, covers);
        let Some(first) = changes.next() else {
            return Self::new(text);
        };
        let (mut output, mut spans) = buffer.take(text.len(), &NORMALIZE);
        append_edits(
            pipeline,
            &mut spans,
            &mut output,
            text,
            0,
            std::iter::once(first).chain(changes),
        );
        Self {
            text: Cow::Owned(output),
            spans,
        }
    }

    pub(crate) fn resume_one_stage(
        &mut self,
        pipeline: Transform,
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
            Transform::NONE,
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

    pub(crate) fn then(&self, pipeline: Transform, buffer: &mut ProjectionBuffer) -> Option<Self> {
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

    pub(crate) fn has_identity_offsets(&self) -> bool {
        self.spans.is_empty()
    }

    // Hits arrive in end order, including suffixes with the same end.
    // Only the last cut strictly before the end can separate this hit.
    pub(crate) fn gap_test(&self) -> impl FnMut(&Range<usize>) -> bool + '_ {
        let mut cuts = self.spans.windows(2).peekable();
        let mut last = 0;
        move |range| {
            while let Some(pair) = cuts.next_if(|pair| pair[0].view_end < range.end) {
                if pair[0].origin_start + pair[0].width < pair[1].origin_start {
                    last = pair[0].view_end;
                }
            }
            range.start < last
        }
    }

    pub(crate) fn copied(&self, range: &Range<usize>) -> bool {
        if self.spans.is_empty() {
            return true;
        }
        let i = self.spans.partition_point(|s| s.view_end <= range.start);
        self.spans[i].copied && range.end <= self.spans[i].view_end
    }

    pub(crate) fn original(&self, range: Range<usize>) -> Range<usize> {
        if self.spans.is_empty() {
            return range;
        }
        let first = self
            .spans
            .partition_point(|span| span.view_end <= range.start);
        let first = &self.spans[first];
        let last = if range.start < range.end && range.end <= first.view_end {
            first
        } else {
            &self.spans[self.spans.partition_point(|span| span.view_end < range.end)]
        };
        first.start(range.start)..last.end(range.end)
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
        if std::ptr::eq(stage, &super::mapping::DELETE)
            && self.text.len() >= 128
            && self.text.is_ascii()
        {
            let (output, spans) = super::mapping::ascii_delete_with::<true, _>(
                &self.text,
                stage,
                || buffer.take(self.text.len(), stage),
                |spans, start, end| {
                    let width = end - start;
                    if let Some(last) = spans.last_mut()
                        && last.origin_start + last.width == start
                    {
                        last.view_end += width;
                        last.width += width;
                    } else {
                        let view_end = spans.last().map_or(0, |last| last.view_end) + width;
                        spans.push(Span {
                            view_end,
                            origin_start: start,
                            width,
                            copied: true,
                        });
                    }
                },
            )?;
            return Some(Self {
                text: Cow::Owned(output),
                spans,
            });
        }
        let mut changes = projected_edits(&self.text, stage);
        let first = changes.next()?;
        // Lowercasing ASCII preserves source offsets even in mixed UTF-8.
        if stage.only_ascii_edits(&self.text, first.0, first.1) {
            return Some(Self {
                text: Cow::Owned(buffer.text.lowercase(&self.text)),
                spans: Vec::new(),
            });
        }
        let (mut output, mut spans) = buffer.take(self.text.len(), stage);
        append_edits(
            Transform::NONE,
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
    pipeline: Transform,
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
        if identity {
            output.push_str(&source[cursor..start]);
        } else {
            append_source_span(spans, output, source, cursor..start, source_offset);
        }
        let before = output.len();
        if !value.as_str().is_empty() {
            value.append_folded(output, pipeline);
        }
        // Inspect the final replacement. A later stage may change the
        // length or remove a scalar generated by normalization.
        if identity
            && (output.len() != before + width
                || width > 1 && output.as_bytes()[before].leading_ones() as usize != width)
        {
            if before != 0 {
                spans.push(Span {
                    view_end: before,
                    origin_start: 0,
                    width: before,
                    copied: true,
                });
            }
            identity = false;
        }
        if !identity && output.len() > before {
            spans.push(Span {
                view_end: output.len(),
                origin_start: source_offset + start,
                width,
                copied: false,
            });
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
#[path = "../../tests/unit/views/projection.rs"]
mod tests;
