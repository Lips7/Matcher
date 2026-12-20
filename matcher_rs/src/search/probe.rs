//! Literal probes for transformed views and delete-only searches.

use std::{borrow::Cow, ops::Range};

use super::{Index, NormalizeScan};
use crate::views::ProcessType;

const MAX_WINDOW_NEEDLE: usize = 128;

impl Index {
    pub(crate) fn first_literal(&self, text: &str) -> Option<Range<usize>> {
        let Self::Literal { finder, .. } = self else {
            unreachable!("the plan requires a single-literal index");
        };
        let start = finder.find(text.as_bytes())?;
        Some(start..start + finder.needle().len())
    }

    /// Find the earliest possible start of a literal in a delete view.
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

    /// A delete-only transform cannot produce a literal's final byte if it is
    /// absent from the original input.
    pub(crate) fn is_delete_literal_possible(&self, text: &str) -> bool {
        memchr::memchr(self.delete_required_byte(), text.as_bytes()).is_some()
    }

    /// For one literal and one transform, probe for an early proof without
    /// allocating the view. On a prefix miss, search the remaining evidence
    /// with an exact windowed or materialized search.
    pub(crate) fn is_match_in_view(&self, pipeline: ProcessType, text: &str) -> bool {
        self.is_match_in_view_filtered(pipeline, text, false)
    }

    /// Compose a multi-stage scalar mapping over a bounded prefix to prove an
    /// early literal hit without allocating intermediate views. Any miss or
    /// budget abort uses the exact fully materialized path.
    pub(crate) fn is_match_in_fused_view(&self, pipeline: ProcessType, text: &str) -> bool {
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
                return true;
            }
        }
        pipeline.with_literal_view(text, |view| self.is_match(view))
    }

    /// Delete only removes bytes. Find the first possible start and end before
    /// probing; an intact literal there also proves a match.
    pub(crate) fn is_match_in_delete_view(&self, text: &str) -> bool {
        const PROBE_BYTES: usize = 64;
        let text = if text.len() > PROBE_BYTES {
            let Some((_, suffix, needle)) = self.literal_start(text) else {
                return false;
            };
            if suffix.len() < needle.len() {
                return false;
            }
            let offset = needle.len() - 1;
            let Some(end) = memchr::memchr(needle[offset], &suffix.as_bytes()[offset..]) else {
                return false;
            };
            if suffix.as_bytes()[..=offset + end].ends_with(needle) {
                return true;
            }
            suffix
        } else {
            text
        };
        self.is_match_in_view_filtered(ProcessType::DELETE, text, true)
    }

    fn is_match_in_view_filtered(&self, pipeline: ProcessType, text: &str, delete: bool) -> bool {
        const PROBE_BYTES: usize = 64;
        if pipeline == ProcessType::NONE {
            return self.is_match(text);
        }
        let text = if pipeline == ProcessType::NORMALIZE {
            match self.normalize_scan(text) {
                NormalizeScan::Found(_) => return true,
                NormalizeScan::Miss => return false,
                NormalizeScan::Resume(start) => &text[start..],
            }
        } else {
            text
        };
        if pipeline.one_stage()
            && text.len() > PROBE_BYTES
            && let Self::Literal { finder, prefix } = self
            && !prefix.is_empty()
        {
            let needle = finder.needle();
            let mut matched = 0;
            if pipeline.probe_prefix(text, PROBE_BYTES, |bytes| {
                kmp_consume(needle, prefix, &mut matched, bytes)
            }) {
                return true;
            }
            if self.can_chunk_literal(pipeline, text) {
                return chunked_find(finder, pipeline, text).is_some();
            }
        }
        // A proven DELETE literal can also match the raw view. If it
        // contains deleted characters the raw companion supplies the proof;
        // otherwise the same occurrence survives in the deleted view.
        if delete
            && let Self::Literal { finder, .. } = self
            && finder.find(text.as_bytes()).is_some()
        {
            return true;
        }
        pipeline.with_literal_view(text, |view| self.is_match(view))
    }
    pub(crate) fn can_chunk_literal(&self, pipeline: ProcessType, text: &str) -> bool {
        pipeline.one_stage()
            && pipeline != ProcessType::DELETE
            && text.len() >= 16 * 1024
            && !text.as_bytes()[..64].is_ascii()
            && matches!(self, Self::Literal { finder, prefix }
                if !prefix.is_empty() && finder.needle().len() <= MAX_WINDOW_NEEDLE)
    }

    pub(crate) fn chunked_literal_range(
        &self,
        pipeline: ProcessType,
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
    Mapped {
        /// Source offset at the end of the processed window.
        end: usize,
        /// Number of output bytes after the hit in that window.
        skip: usize,
    },
}

fn chunked_find(
    finder: &memchr::memmem::Finder<'_>,
    pipeline: ProcessType,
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
