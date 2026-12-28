//! Project bounded pieces of long input. Only scalar-local pipelines can be
//! split independently. An arbitrarily long deletion run can span many tiles.
use std::ops::Range;

use super::LiteralPositions;
use crate::{
    compiler::Group,
    query::Bitmap,
    search::MAX_OVERLAP_PATTERN,
    views::{CACHE_BYTES, ProjectionBuffer, Transform},
};

pub(super) fn collect(
    group: &Group,
    pipeline: Transform,
    text: &str,
    buffer: &mut ProjectionBuffer,
    bitmap: &mut Bitmap,
    record: &mut impl FnMut(&Group, usize, Range<usize>),
) -> bool {
    let width = group.index.max_pattern_len();
    if text.len() <= CACHE_BYTES
        || pipeline.is_empty()
        || pipeline.spaced()
        || width > MAX_OVERLAP_PATTERN
    {
        return false;
    }

    let mut positions = LiteralPositions::new(group, bitmap);
    let mut base = 0;
    let keep = width - 1;
    let mut tail = String::with_capacity(2 * keep);
    let mut starts = [0; MAX_OVERLAP_PATTERN];
    while base < text.len() && positions.remaining > 0 {
        let end = text.floor_char_boundary(base + CACHE_BYTES);
        let view = pipeline.projected_with(&text[base..end], buffer);
        let flat = &*view.text;
        let previous = tail.len();
        if previous > 0 && !flat.is_empty() {
            // Every match across the cut fits in the last and first M-1
            // bytes. A tail-only match was already delivered by the last scan.
            tail.push_str(&flat[..flat.floor_char_boundary(keep)]);
            positions.scan(
                &tail,
                |span| {
                    debug_assert!(span.end > previous);
                    let range =
                        view.original(span.start.saturating_sub(previous)..span.end - previous);
                    let start = if span.start < previous {
                        starts[span.start]
                    } else {
                        base + range.start
                    };
                    start..base + range.end
                },
                &mut *record,
            );
            tail.truncate(previous);
        }
        if positions.remaining > 0 {
            positions.scan(
                flat,
                |span| {
                    let range = view.original(span);
                    base + range.start..base + range.end
                },
                &mut *record,
            );
        }
        if positions.remaining > 0 && end < text.len() && keep != 0 {
            // Only source starts are needed for the next cut. Round up,
            // since no valid UTF-8 match starts inside a scalar.
            let drop = tail.ceil_char_boundary((previous + flat.len()).saturating_sub(keep));
            tail.drain(..drop);
            starts.copy_within(drop..previous, 0);
            let from = flat.ceil_char_boundary(flat.len().saturating_sub(keep));
            for (offset, ch) in flat[from..].char_indices() {
                let start = from + offset;
                starts[tail.len() + offset] =
                    base + view.original(start..start + ch.len_utf8()).start;
            }
            tail.push_str(&flat[from..]);
        }
        view.recycle(buffer);
        base = end;
    }
    true
}
