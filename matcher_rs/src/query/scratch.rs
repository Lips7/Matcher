//! Reusable query, view and fact state.

use std::{
    collections::{HashMap, HashSet},
    num::NonZeroUsize,
};

use super::{
    position::{SegmentPosition, ViewRank},
    slots::Slots,
};
use crate::{
    compiler::{CompiledSegment, Group},
    views::ProjectionBuffer,
};

#[derive(Default)]
pub(super) struct ResultSlot {
    epoch: u32,
    proved: bool,
    pub(super) vetoed: bool,
    pub(super) range: Option<(usize, usize)>,
}

impl ResultSlot {
    pub(super) fn begin(&mut self, epoch: u32) {
        if self.epoch != epoch {
            *self = Self {
                epoch,
                ..Self::default()
            };
        }
    }
}

#[derive(Default)]
pub(super) struct Count {
    pub(super) epoch: u32,
    pub(super) value: usize,
}

impl Count {
    pub(super) fn increment_until(&mut self, epoch: u32, threshold: usize) -> bool {
        if self.epoch != epoch {
            self.epoch = epoch;
            self.value = 0;
        }
        if self.value >= threshold {
            return false;
        }
        self.value += 1;
        self.value == threshold
    }
}

pub(super) fn ensure_len<T: Default>(slots: &mut Vec<T>, len: usize) {
    if slots.len() < len {
        slots.resize_with(len, T::default);
    }
}

pub(crate) struct Scratch {
    pub(super) projection: ProjectionBuffer,
    pub(super) query_epoch: u32,
    pub(super) view_epoch: u32,
    pub(super) results: Vec<ResultSlot>,
    pub(super) candidates: Vec<usize>,
    pub(super) segments: Vec<Count>,
    pub(super) positive: Vec<Count>,
    pub(super) canonical: HashSet<NonZeroUsize>,
    pub(super) aggregate_rules: HashMap<usize, usize>,
    pub(super) facts: Vec<Count>,
    pub(super) fact_epoch: u32,
    pub(super) positions: Slots<SegmentPosition>,
    pub(super) position_ranks: Slots<ViewRank>,
    pub(super) cross_positions: HashMap<NonZeroUsize, (usize, (usize, usize), usize)>,
}

impl Scratch {
    pub(crate) fn new() -> Self {
        Self {
            projection: ProjectionBuffer::default(),
            query_epoch: 0,
            view_epoch: 0,
            results: Vec::new(),
            candidates: Vec::new(),
            segments: Vec::new(),
            positive: Vec::new(),
            canonical: HashSet::new(),
            aggregate_rules: HashMap::new(),
            facts: Vec::new(),
            fact_epoch: 0,
            positions: Slots::default(),
            position_ranks: Slots::default(),
            cross_positions: HashMap::new(),
        }
    }

    pub(super) fn start(&mut self, count: usize) {
        self.query_epoch = self.query_epoch.wrapping_add(1);
        if self.query_epoch == 0 {
            self.results.clear();
            self.query_epoch = 1;
        }
        self.results
            .resize_with(count.max(self.results.len()), ResultSlot::default);
        self.canonical.clear();
        self.aggregate_rules.clear();
        self.cross_positions.clear();
        self.candidates.clear();
    }

    pub(super) fn view(&mut self, group: &Group) {
        self.view_epoch = self.view_epoch.wrapping_add(1);
        if self.view_epoch == 0 {
            self.segments.clear();
            self.positive.clear();
            self.view_epoch = 1;
        }
        ensure_len(&mut self.segments, group.segments.len());
        ensure_len(&mut self.positive, group.rules.len());
    }

    #[inline]
    pub(super) fn result(&mut self, index: usize) -> &mut ResultSlot {
        let result = &mut self.results[index];
        result.begin(self.query_epoch);
        result
    }

    #[inline]
    pub(super) fn is_vetoed(&self, index: usize) -> bool {
        self.results
            .get(index)
            .is_some_and(|state| state.epoch == self.query_epoch && state.vetoed)
    }

    pub(super) fn proof(&mut self, index: usize) {
        let result = self.result(index);
        if !result.proved {
            result.proved = true;
            self.candidates.push(index);
        }
    }

    /// Count a satisfied positive segment once, including across views.
    #[inline]
    pub(super) fn positive_proof(
        &mut self,
        segment: &CompiledSegment,
        global: usize,
        threshold: usize,
    ) -> bool {
        if let Some(id) = segment.canonical_id {
            if !self.canonical.insert(id) {
                return false;
            }
            let count = self.aggregate_rules.entry(global).or_default();
            *count = (*count + 1).min(threshold);
            *count == threshold
        } else {
            self.positive[segment.local_rule].increment_until(self.view_epoch, threshold)
        }
    }
}
