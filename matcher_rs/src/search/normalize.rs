use std::ops::Range;

use memchr::memmem::Finder;

use super::Index;
use crate::views::{NORMALIZE_ASCII_FOLD_SAFE, ascii_uppercase};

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
