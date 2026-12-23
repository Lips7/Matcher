//! Select transformed DFA scans. Only a compiled Stream group proves that
//! all its literals are ASCII and unconditional. Input samples affect cost only.
use std::iter::Peekable;

use aho_corasick::dfa::DFA;

use super::{Compiled, ExistencePlan, Group, GroupPlan};
use crate::{search::MIN_BLOCK_BYTES, views::Transform};

const SAMPLE: usize = 128;

pub(crate) enum Stream<'a> {
    Pair(&'a Group, &'a DFA, &'a DFA),
    Single(&'a DFA),
    Separate,
}

impl Group {
    pub(crate) fn paired_dfas<'a>(&'a self, next: &'a Group) -> Option<(&'a DFA, &'a DFA)> {
        if self.pipeline != Transform::DELETE
            || next.pipeline != Transform::NORMALIZE
            || !matches!(self.plan, GroupPlan::Stream)
            || !matches!(next.plan, GroupPlan::Stream)
        {
            return None;
        }
        Some((self.index.dfa()?, next.index.dfa()?))
    }

    // Consume the neighbor only when both views actually share a traversal.
    // ASCII pairs can compact Delete and run independent lanes. For short
    // position queries a single stream avoids building a source map.
    pub(crate) fn exhaustive_stream<'a, const POSITIONS: bool>(
        &'a self,
        text: &str,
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
        let dfa = if POSITIONS {
            self.stream_dfa::<false>(text)
        } else {
            self.normalize_id_dfa(text)
        };
        dfa.map_or(Stream::Separate, Stream::Single)
    }

    pub(crate) fn normalize_id_dfa(&self, text: &str) -> Option<&DFA> {
        if self.pipeline != Transform::NORMALIZE
            || !matches!(self.plan, GroupPlan::Stream)
            || text.len() < MIN_BLOCK_BYTES
        {
            return None;
        }
        let mid = text.len() / 2;
        if text.as_bytes()[mid..mid + SAMPLE].is_ascii() {
            return None;
        }
        self.index.dfa()
    }

    pub(crate) fn stream_dfa<const FIRST: bool>(&self, text: &str) -> Option<&DFA> {
        if !matches!(self.plan, GroupPlan::Stream) {
            return None;
        }
        let normalize = self.pipeline == Transform::NORMALIZE;
        if normalize && text.is_ascii() {
            return None;
        }
        // A clean ASCII run favors the existing lane scanner. Sampling
        // affects only the choice of plan, never which bytes it searches.
        let mid = text.len() / 2;
        if text.len() >= MIN_BLOCK_BYTES
            && let Some(sample) = text.get(mid..mid + SAMPLE)
            && sample.is_ascii()
            && ((normalize && !FIRST) || (!normalize && Transform::unchanged_by_delete(sample)))
        {
            return None;
        }
        self.index.dfa()
    }
}

impl Compiled {
    #[inline]
    pub(crate) fn use_stream_pair(&self, text: &str) -> bool {
        matches!(self.existence_plan, ExistencePlan::StreamPair)
            && text.len() >= crate::search::MIN_BLOCK_BYTES
    }
}
