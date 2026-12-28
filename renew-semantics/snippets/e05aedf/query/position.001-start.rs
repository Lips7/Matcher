mod tiles;

use std::{
    borrow::Cow,
    ops::{ControlFlow, Range},
};

use super::{Scratch, stream::Goal};
use crate::{
    Match,
    compiler::{Compiled, Group},
    views::{Projected, Transform},
};

// A literal's first occurrence has its earliest source range. One
// document set covers the entire projection, including overlapping tiles.
struct LiteralPositions<'a> {
    group: &'a Group,
    seen: super::Seen<'a>,
    remaining: usize,
}

impl<'a> LiteralPositions<'a> {
    fn new(group: &'a Group, bitmap: &'a mut super::Bitmap) -> Self {
        let remaining = group.literal_count();
        Self {
            group,
            seen: super::Seen::new(remaining, bitmap),
            remaining,
        }
    }

    fn scan(
        &mut self,
        text: &str,
        map: impl Fn(Range<usize>) -> Range<usize>,
        mut record: impl FnMut(&Group, usize, Range<usize>),
    ) {
        let group = self.group;
        let hit = |pattern, span| {
            record(group, pattern, map(span));
            self.remaining -= 1;
            if self.remaining == 0 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let _ = group.distinct_literals(text, &mut self.seen, hit);
    }
}

// A shared prefix must support later transformations. A final expression
// view only needs to resolve the two endpoints of a nonempty match.
enum PositionView<'a, 'b> {
    Shared(&'b Projected<'a>),
    Full(Projected<'a>),
    Deferred(Cow<'a, str>),
    Packed(String, Vec<u16>),
}

impl PositionView<'_, '_> {
    fn text(&self) -> &str {
        match self {
            Self::Packed(text, _) => text,
            Self::Deferred(text) => text,
            Self::Full(view) => &view.text,
            Self::Shared(view) => &view.text,
        }
    }

    fn original(
        &self,
        span: Range<usize>,
        map: &mut impl FnMut(Range<usize>) -> Range<usize>,
    ) -> Range<usize> {
        match self {
            Self::Packed(_, offsets) => {
                usize::from(offsets[span.start])..usize::from(offsets[span.end - 1]) + 1
            }
            Self::Deferred(Cow::Borrowed(_)) => span,
            Self::Deferred(Cow::Owned(_)) => map(span),
            Self::Full(view) => view.original(span),
            Self::Shared(view) => view.original(span),
        }
    }

    // Resume at the source scalar supplying the last M-1 retained bytes.
    // Include an entire expansion if the cut falls inside it.
    fn overlap_start(&self, width: usize, source_len: usize) -> usize {
        let flat = self.text();
        if flat.is_empty() || width == 1 {
            return source_len;
        }
        let at = flat.floor_char_boundary(flat.len().saturating_sub(width - 1));
        self.original(at..flat.len(), &mut |_| unreachable!()).start
    }

    fn projected(&self) -> &Projected<'_> {
        match self {
            Self::Shared(view) => view,
            Self::Full(view) => view,
            Self::Packed(..) | Self::Deferred(_) => unreachable!(),
        }
    }
