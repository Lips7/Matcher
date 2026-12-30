//! Select complete scans over source text. Only a compiled Stream group proves that
//! all its literals are ASCII and unconditional. Input samples affect cost only.
use std::{iter::Peekable, ops::ControlFlow};

use crate::search::Dfa;

use crate::compiler::{Compiled, ExistencePlan, Group};
use crate::{search::MIN_BLOCK_BYTES, views::Transform};

const SAMPLE: usize = 128;

pub(super) enum Stream<'a> {
    Pair(&'a Group, &'a Dfa, &'a Dfa),
    Single(&'a Dfa),
    // Only an incomplete set of IDs may still need the edit check.
    Source(
        &'a crate::search::InStartOrder,
        Option<&'a crate::search::Impact>,
    ),
    Separate,
}

#[derive(Clone, Copy)]
pub(crate) enum Goal {
    Witness,
    Ids,
    // Distinct from Ids. A witness with pending vetoes also needs a
    // complete scan, but still reads the ordinary nomination list.
    MaskedIds,
    First,
    Positions,
}

impl Group {
    // Consume the neighbor only when both views actually share a traversal.
    // ASCII pairs can compact Delete and run independent lanes. For short
    // position queries a single stream avoids building a source map.
    pub(super) fn exhaustive_stream<'a>(
        &'a self,
        text: &str,
        goal: Goal,
        groups: &mut Peekable<impl Iterator<Item = &'a Group>>,
    ) -> Stream<'a> {
        if self.pipeline == Transform::DELETE
            && let Some(&next) = groups.peek()
            && let Some((d, n)) = self.paired_dfas(next)
        {
            if !text.is_ascii() {
                groups.next();
                return Stream::Pair(next, d, n);
            }
            if text.len() >= MIN_BLOCK_BYTES {
                return Stream::Separate;
            }
        }
        if let Some((prefix, deferred)) = self.source_scan(text, goal) {
            return Stream::Source(prefix, deferred);
        }
        self.stream_dfa(text, goal)
            .map_or(Stream::Separate, Stream::Single)
    }

    #[inline]
    pub(super) fn source_scan(
        &self,
        text: &str,
        goal: Goal,
    ) -> Option<(&crate::search::InStartOrder, Option<&crate::search::Impact>)> {
        // A source scan is complete if no edit can supply a dictionary
        // character. Leave unbounded inputs to the tiled scanner.
        if (crate::search::Impact::MIN_CHECK_BYTES..=crate::views::CACHE_BYTES)
            .contains(&text.len())
            && let Some(prefix) = self.source_prefix()
            && let Some(impact) = &prefix.impact
        {
            // A local mask can settle every ID on an early source
            // prefix. For larger rule sets check for edits first so
            // projection cannot require a second full document scan.
            if matches!(goal, Goal::Ids) && self.literal_masks().is_some() {
                return Some((prefix, Some(impact)));
            }
            if impact.clear(text) {
                return Some((prefix, None));
            }
        }
        None
    }

    #[inline]
    pub(crate) fn stream_dfa(&self, text: &str, goal: Goal) -> Option<&Dfa> {
        let dfa = self.stream_index()?;
        let long = text.len() >= MIN_BLOCK_BYTES;
        let sample = || {
            let mid = text.len() / 2;
            text.get(mid..mid + SAMPLE).filter(|s| s.is_ascii())
        };
        // Normalize can bypass the view for ASCII. Earliest-match queries
        // need proof for the full text; exhaustive scans can use a sample.
        let stream = match (self.pipeline, goal) {
            (Transform::NORMALIZE, Goal::Ids) => long && sample().is_none(),
            (Transform::NORMALIZE, Goal::Positions) if long => sample().is_none(),
            (Transform::NORMALIZE, _) => !text.is_ascii(),
            (_, Goal::Ids) => false,
            _ => !long || !sample().is_some_and(Transform::unchanged_by_delete),
        };
        stream.then_some(dfa)
    }

    // Paired views have independent pattern namespaces. A literal only
    // needs a source range for its first occurrence in each view.
    pub(super) fn stream_positions<'a>(
        &'a self,
        text: &str,
        groups: &mut Peekable<impl Iterator<Item = &'a Group>>,
        bitmap: &mut super::Bitmap,
        mut hit: impl FnMut(&Group, usize, std::ops::Range<usize>),
    ) -> bool {
        let goal = Goal::Positions;
        let resolve = Transform::source_range_from_end;
        let scan = self.exhaustive_stream(text, goal, groups);
        let base = self.literal_count();
        let mut remaining = match scan {
            Stream::Pair(other, ..) => base + other.literal_count(),
            Stream::Single(_) | Stream::Source(..) => base,
            Stream::Separate => {
                return self.scan_shifts(text, groups, goal, resolve, hit);
            }
        };
        let mut seen = super::Seen::new(remaining, bitmap);
        let mut visit = |group: &Group, key, pattern, prefix: &str, skip, len| {
            if seen.insert(key) {
                hit(group, pattern, resolve(group.pipeline, prefix, skip, len));
                remaining -= 1;
                if remaining == 0 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        };
        match scan {
            Stream::Pair(other, delete, normalize) => {
                let _ = Transform::scan_pair::<false, _>(
                    delete,
                    normalize,
                    text,
                    |stage, pattern, prefix, skip, len| {
                        if stage == Transform::DELETE {
                            visit(self, pattern, pattern, prefix, skip, len)
                        } else {
                            visit(other, base + pattern, pattern, prefix, skip, len)
                        }
                    },
                );
            }
            Stream::Single(dfa) => {
                let _ = self
                    .pipeline
                    .scan_dfa::<false>(dfa, text, |pattern, prefix, skip, len| {
                        visit(self, pattern, pattern, prefix, skip, len)
                    });
            }
            Stream::Source(index, deferred) => {
                debug_assert!(deferred.is_none());
                let _ = index.visit(text, &mut |id, span| {
                    if seen.insert(id) {
                        hit(self, id, span);
                        remaining -= 1;
                        if remaining == 0 {
                            return ControlFlow::Break(());
                        }
                    }
                    ControlFlow::Continue(())
                });
            }
            Stream::Separate => unreachable!(),
        }
        true
    }

    pub(super) fn shift(&self, text: &str) -> Option<&crate::views::Shift> {
        let plan = self.shift_plan()?;
        (self.pipeline == Transform::DELETE || !text.is_ascii()).then_some(plan)
    }

    // The next group can share decoding only when its own plan accepts
    // this input. Leave other views in the iterator for normal evaluation.
    pub(super) fn scan_shifts<'a, T>(
        &'a self,
        text: &str,
        groups: &mut Peekable<impl Iterator<Item = &'a Group>>,
        goal: Goal,
        resolve: impl Fn(Transform, &str, usize, usize) -> T,
        mut hit: impl FnMut(&Group, usize, T),
    ) -> bool {
        let Some(plan) = self.shift(text) else {
            return false;
        };
        // IDs can compact ASCII deletions without tracking source offsets.
        if matches!(goal, Goal::Ids) && self.pipeline == Transform::DELETE && text.is_ascii() {
            return false;
        }
        if let Some(&next) = groups.peek()
            && let Some(other) = next.shift(text)
        {
            groups.next();
            crate::views::Shift::scan(
                [plan, other],
                text,
                false,
                resolve,
                &mut |i, pattern, proof| hit([self, next][i], pattern, proof),
            );
        } else {
            crate::views::Shift::scan([plan], text, false, resolve, &mut |_, pattern, proof| {
                hit(self, pattern, proof)
            });
        }
        true
    }
}

impl Compiled {
    #[inline]
    pub(super) fn stream_pair(&self, text: &str) -> Option<(&Group, &Group, &Dfa, &Dfa)> {
        if text.len() < MIN_BLOCK_BYTES || !matches!(self.existence_plan, ExistencePlan::StreamPair)
        {
            return None;
        }
        let [delete, normalize] = self.groups.as_slice() else {
            return None;
        };
        let (d, n) = delete.paired_dfas(normalize)?;
        Some((delete, normalize, d, n))
    }
}
