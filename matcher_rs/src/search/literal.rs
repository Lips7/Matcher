use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use memchr::memmem::Finder;

use super::Index;
use crate::views::{NORMALIZE_ASCII_FOLD_SAFE, Transform, ascii_uppercase};

const MAX_WINDOW_NEEDLE: usize = 128;

impl Index {
    pub(crate) fn first_literal(&self, text: &str) -> Option<Range<usize>> {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the plan requires a single-literal index");
        };
        let start = finder.find(text.as_bytes())?;
        Some(start..start + finder.needle().len())
    }

    #[inline]
    pub(crate) fn literal_start<'a>(&self, text: &'a str) -> Option<(usize, &'a str, &[u8])> {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the literal start requires a single-literal index");
        };
        let needle = finder.needle();
        let start = memchr::memchr(needle[0], text.as_bytes())?;
        // The first byte of a UTF-8 literal cannot be a continuation byte.
        Some((start, &text[start..], needle))
    }

    fn delete_required_byte(&self) -> u8 {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the delete prefilter requires a single-literal index");
        };
        *finder
            .needle()
            .last()
            .expect("indexed literals are nonempty")
    }

    pub(crate) fn is_delete_literal_possible(&self, text: &str) -> bool {
        memchr::memchr(self.delete_required_byte(), text.as_bytes()).is_some()
    }

    // A conclusive probe ends the query. Otherwise the caller transforms
    // the returned source suffix using its own scratch storage.
    pub(crate) fn probe_view<'a>(
        &self,
        pipeline: Transform,
        text: &'a str,
        single: bool,
    ) -> ControlFlow<bool, &'a str> {
        if single && pipeline == Transform::DELETE {
            self.probe_delete(text)
        } else if single && pipeline.bits().count_ones() > 1 {
            self.probe_fused(pipeline, text)
        } else {
            self.probe_filtered(pipeline, text, false)
        }
    }

    // Compose a multi-stage scalar mapping over a bounded prefix to prove an
    // early literal hit without allocating intermediate views. Any miss or
    // budget abort uses the exact fully materialized path.
    fn probe_fused<'a>(&self, pipeline: Transform, text: &'a str) -> ControlFlow<bool, &'a str> {
        const MIN_TEXT_BYTES: usize = 8 * 1024;
        const PROBE_BYTES: usize = 16;
        // Only inspect the short byte prefix after the long-input gate; this
        // avoids work on the small-input path and never slices UTF-8 text.
        if text.len() >= MIN_TEXT_BYTES
            && text.as_bytes()[..PROBE_BYTES]
                .iter()
                .any(|byte| !byte.is_ascii())
            && let Self::Literal { finder, prefix } = self
            && !prefix.is_empty()
        {
            let needle = finder.needle();
            let mut matched = 0;
            if pipeline.probe_prefix_fused(text, PROBE_BYTES, |bytes| {
                kmp_consume(needle, prefix, &mut matched, bytes)
            }) == Some(true)
            {
                return ControlFlow::Break(true);
            }
        }
        ControlFlow::Continue(text)
    }

    fn probe_delete<'a>(&self, text: &'a str) -> ControlFlow<bool, &'a str> {
        const PROBE_BYTES: usize = 64;
        let text = if text.len() > PROBE_BYTES {
            let Some((_, suffix, needle)) = self.literal_start(text) else {
                return ControlFlow::Break(false);
            };
            if suffix.len() < needle.len() {
                return ControlFlow::Break(false);
            }
            let offset = needle.len() - 1;
            let Some(end) = memchr::memchr(needle[offset], &suffix.as_bytes()[offset..]) else {
                return ControlFlow::Break(false);
            };
            if suffix.as_bytes()[..=offset + end].ends_with(needle) {
                return ControlFlow::Break(true);
            }
            suffix
        } else {
            text
        };
        self.probe_filtered(Transform::DELETE, text, true)
    }

    fn probe_filtered<'a>(
        &self,
        pipeline: Transform,
        text: &'a str,
        delete: bool,
    ) -> ControlFlow<bool, &'a str> {
        const PROBE_BYTES: usize = 64;
        if pipeline == Transform::NONE {
            return ControlFlow::Break(self.is_match(text));
        }
        let text = if pipeline == Transform::NORMALIZE {
            match self.normalize_scan(text) {
                NormalizeScan::Found(_) => return ControlFlow::Break(true),
                NormalizeScan::Miss => return ControlFlow::Break(false),
                NormalizeScan::Resume(start) => &text[start..],
            }
        } else {
            text
        };
        if pipeline.one_scalar_stage()
            && text.len() > PROBE_BYTES
            && let Self::Literal { finder, prefix } = self
            && !prefix.is_empty()
        {
            let needle = finder.needle();
            let mut matched = 0;
            if pipeline.probe_prefix(text, PROBE_BYTES, |bytes| {
                kmp_consume(needle, prefix, &mut matched, bytes)
            }) {
                return ControlFlow::Break(true);
            }
            if self.can_chunk_literal(pipeline, text) {
                return ControlFlow::Break(chunked_find(finder, pipeline, text).is_some());
            }
        }
        // A proven DELETE literal can also match the raw view. If it
        // contains deleted characters the raw companion supplies the proof;
        // otherwise the same occurrence survives in the deleted view.
        if delete
            && let Self::Literal { finder, .. } = self
            && finder.find(text.as_bytes()).is_some()
        {
            return ControlFlow::Break(true);
        }
        ControlFlow::Continue(text)
    }

    pub(crate) fn can_chunk_literal(&self, pipeline: Transform, text: &str) -> bool {
        pipeline.one_scalar_stage()
            && pipeline != Transform::DELETE
            && text.len() >= 16 * 1024
            && !text.as_bytes()[..64].is_ascii()
            && matches!(self, Self::Literal { finder, prefix }
                if !prefix.is_empty() && finder.needle().len() <= MAX_WINDOW_NEEDLE)
    }

    pub(crate) fn chunked_literal_range(
        &self,
        pipeline: Transform,
        text: &str,
    ) -> Option<Range<usize>> {
        let Self::Literal { finder, .. } = self else {
            unreachable!("chunking requires a literal");
        };
        let hit = chunked_find(finder, pipeline, text)?;
        Some(match hit {
            WindowHit::Direct(range) => range,
            WindowHit::Mapped { end, skip } => {
                pipeline.source_range_from_end(&text[..end], skip, finder.needle().len())
            }
        })
    }
}

enum WindowHit {
    Direct(Range<usize>),
    Mapped { end: usize, skip: usize },
}

fn chunked_find(
    finder: &memchr::memmem::Finder<'_>,
    pipeline: Transform,
    mut text: &str,
) -> Option<WindowHit> {
    let original = text;
    let keep = finder.needle().len() - 1;
    let mut scratch = [0u8; 2 * MAX_WINDOW_NEEDLE];
    let mut carry = 0;
    while !text.is_empty() {
        // Single-stage mappings operate independently on complete scalars.
        let end = text.floor_char_boundary(text.len().min(8 * 1024));
        let source_base = original.len() - text.len();
        let (chunk, rest) = text.split_at(end);
        text = rest;
        let view = pipeline.apply(chunk);
        let bytes = view.as_bytes();
        let head = bytes.len().min(keep);
        scratch[carry..carry + head].copy_from_slice(&bytes[..head]);
        if carry + head > keep
            && let Some(start) = finder.find(&scratch[..carry + head])
        {
            // A boundary hit starts in the carry and ends in this window,
            // so it precedes every local hit.
            let in_current = start + finder.needle().len() - carry;
            let skip = bytes.len() - in_current;
            return Some(WindowHit::Mapped {
                end: source_base + end,
                skip,
            });
        }
        if let Some(start) = finder.find(bytes) {
            let len = finder.needle().len();
            return Some(match view {
                Cow::Borrowed(_) => {
                    WindowHit::Direct(source_base + start..source_base + start + len)
                }
                Cow::Owned(_) => WindowHit::Mapped {
                    end: source_base + end,
                    skip: bytes.len() - start - len,
                },
            });
        }

        // Keep bytes even when the tail starts inside a scalar.
        // Empty outputs leave the carry intact.
        if bytes.len() >= keep {
            scratch[..keep].copy_from_slice(&bytes[bytes.len() - keep..]);
            carry = keep;
        } else {
            let total = carry + head;
            carry = total.min(keep);
            scratch.copy_within(total - carry..total, 0);
        }
    }
    None
}

#[inline(always)]
fn kmp_consume(needle: &[u8], prefix: &[usize], matched: &mut usize, bytes: &[u8]) -> bool {
    for &byte in bytes {
        while *matched > 0 && needle[*matched] != byte {
            *matched = prefix[*matched - 1];
        }
        if needle[*matched] == byte {
            *matched += 1;
            if *matched == needle.len() {
                return true;
            }
        }
    }
    false
}

pub(super) fn failure_links(needle: &[u8]) -> Vec<usize> {
    let mut links = vec![0; needle.len()];
    let mut matched = 0;
    for (i, &byte) in needle.iter().enumerate().skip(1) {
        while matched > 0 && needle[matched] != byte {
            matched = links[matched - 1];
        }
        if needle[matched] == byte {
            matched += 1;
        }
        links[i] = matched;
    }
    links
}

pub(crate) enum NormalizeScan {
    Found(Range<usize>),
    Miss,
    Resume(usize),
}

impl Index {
    // Search ASCII windows, leaving enough source bytes for a match spanning
    // the first non-ASCII scalar. Resume always points to a UTF-8 boundary.
    pub(crate) fn normalize_scan(&self, text: &str) -> NormalizeScan {
        if text.as_bytes().first().is_some_and(|byte| !byte.is_ascii()) {
            return NormalizeScan::Resume(0);
        }
        let Self::Literal { finder, .. } = self else {
            return NormalizeScan::Resume(0);
        };
        let needle = finder.needle();
        if !NORMALIZE_ASCII_FOLD_SAFE || needle.is_empty() || needle.len() > 64 {
            return NormalizeScan::Resume(0);
        }

        let bytes = text.as_bytes();
        let overlap = needle.len() - 1;
        let mut start: usize = 0;
        loop {
            let limit = if start == 0 { 64 } else { 2048 };
            let end = bytes.len().min(start.saturating_add(limit));
            let chunk = &bytes[start..end];
            // Start is a character boundary; a failed slice ends inside a
            // non-ASCII scalar, whose leading byte the scan can locate.
            let text_chunk = text.get(start..end);
            let (found, ascii_len) = if start == 0 {
                scan_window::<64>(finder, chunk, text_chunk)
            } else {
                scan_window::<2048>(finder, chunk, text_chunk)
            };
            if let Some(offset) = found {
                let from = start + offset;
                return NormalizeScan::Found(from..from + needle.len());
            }
            if ascii_len < chunk.len() {
                return NormalizeScan::Resume(start + ascii_len.saturating_sub(overlap));
            }
            if end == bytes.len() {
                return NormalizeScan::Miss;
            }
            start = end - overlap;
        }
    }
}

#[inline]
fn scan_window<const N: usize>(
    finder: &Finder<'_>,
    chunk: &[u8],
    text_chunk: Option<&str>,
) -> (Option<usize>, usize) {
    let ascii_len = match text_chunk.and_then(ascii_uppercase) {
        Some(false) => return (finder.find(chunk), chunk.len()),
        Some(true) => chunk.len(),
        None => chunk.iter().position(|byte| !byte.is_ascii()).unwrap(),
    };
    let mut window = [0u8; N];
    let folded = &mut window[..ascii_len];
    for (dst, &src) in folded.iter_mut().zip(&chunk[..ascii_len]) {
        *dst = src.to_ascii_lowercase();
    }
    (finder.find(folded), ascii_len)
}

#[cfg(test)]
#[path = "../../tests/unit/search/normalize.rs"]
mod tests;
