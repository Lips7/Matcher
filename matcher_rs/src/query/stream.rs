//! Select transformed DFA scans. Only a compiled Stream group proves that
//! all its literals are ASCII and unconditional. Input samples affect cost only.
use std::iter::Peekable;

use crate::search::Dfa;

use crate::compiler::{Compiled, ExistencePlan, Group};
use crate::{search::MIN_BLOCK_BYTES, views::Transform};

const SAMPLE: usize = 128;

pub(super) enum Stream<'a> {
    Pair(&'a Group, &'a Dfa, &'a Dfa),
    Single(&'a Dfa),
    Separate,
}

#[derive(Clone, Copy)]
pub(crate) enum Goal {
    Ids,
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
        self.stream_dfa(text, goal)
            .map_or(Stream::Separate, Stream::Single)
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
