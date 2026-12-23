use super::{
    position::{CrossPosition, SegmentPosition, ViewRank},
    slots::Slots,
};
use crate::{
    compiler::{CompiledSegment, Group, LocalRuleIndex, RuleIndex, SegmentIndex},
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
    // Grow only for a proof or veto. A query with neither needs no slots.
    #[inline]
    pub(super) fn touch(slots: &mut Vec<Self>, index: usize, epoch: u32) -> &mut Self {
        if index >= slots.len() {
            observe!(ResultGrowths, usize::from(index >= slots.capacity()));
            slots.resize_with(index + 1, Self::default);
            observe!(peak MaxResultSlots,slots.capacity());
        }
        let slot = &mut slots[index];
        if slot.epoch != epoch {
            *slot = Self {
                epoch,
                ..Self::default()
            };
        }
        slot
    }
}

#[derive(Default)]
pub(super) struct Count {
    pub(super) epoch: u32,
    value: usize,
}

impl Count {
    pub(super) fn reached(&self, epoch: u32, threshold: usize) -> bool {
        self.epoch == epoch && self.value >= threshold
    }

    // The occurrence that reaches the limit must still reach subscribers.
    #[inline]
    pub(super) fn already_saturated(&mut self, epoch: u32, limit: usize) -> bool {
        if self.epoch == epoch && self.value >= limit {
            return true;
        }
        self.increment_until(epoch, limit);
        false
    }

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

fn ensure_len<T: Default>(slots: &mut Vec<T>, len: usize) {
    if slots.len() < len {
        slots.resize_with(len, T::default);
    }
}

pub(crate) struct Scratch {
    pub(super) projection: ProjectionBuffer,
    pub(super) query_epoch: u32,
    pub(super) view_epoch: u32,
    pub(super) results: Vec<ResultSlot>,
    pub(super) candidates: Vec<RuleIndex>,
    pub(super) anchors: Vec<LocalRuleIndex>,
    pub(super) segments: Vec<Count>,
    pub(super) positive: Vec<Count>,
    canonical: Vec<u32>,
    aggregate_rules: Slots<usize>,
    pub(super) patterns: super::Bitmap,
    pub(super) facts: Vec<Count>,
    fact_epoch: u32,
    pub(super) positions: Slots<SegmentPosition>,
    pub(super) position_ranks: Slots<ViewRank>,
    pub(super) cross_positions: Slots<Option<CrossPosition>>,
}

impl Scratch {
    pub(crate) fn new() -> Self {
        Self {
            projection: ProjectionBuffer::default(),
            query_epoch: 0,
            view_epoch: 0,
            results: Vec::new(),
            candidates: Vec::new(),
            anchors: Vec::new(),
            segments: Vec::new(),
            positive: Vec::new(),
            canonical: Vec::new(),
            aggregate_rules: Slots::default(),
            patterns: super::Bitmap::default(),
            facts: Vec::new(),
            fact_epoch: 0,
            positions: Slots::default(),
            position_ranks: Slots::default(),
            cross_positions: Slots::default(),
        }
    }

    pub(super) fn start(&mut self) {
        observe!(ScratchStarts);
        self.query_epoch = self.query_epoch.wrapping_add(1);
        if self.query_epoch == 0 {
            self.results.clear();
            self.canonical.clear();
            self.query_epoch = 1;
        }
        observe!(peak MaxResultSlots,self.results.capacity());
        self.aggregate_rules.clear();
        self.cross_positions.clear();
        self.candidates.clear();
        self.anchors.clear();
    }

    // Fact counters are split off while scanning so the subscriber callback
    // can independently borrow the rest of the scratch state.
    pub(super) fn begin_facts(&mut self, facts: &mut Vec<Count>, count: usize) -> u32 {
        self.fact_epoch = self.fact_epoch.wrapping_add(1);
        if self.fact_epoch == 0 {
            facts.clear();
            self.fact_epoch = 1;
        }
        ensure_len(facts, count);
        self.fact_epoch
    }

    pub(super) fn view(&mut self, group: &Group) {
        self.view_epoch = self.view_epoch.wrapping_add(1);
        if self.view_epoch == 0 {
            self.segments.clear();
            self.positive.clear();
            self.view_epoch = 1;
        }
        observe!(ViewStarts);
        observe!(
            SegmentGrowths,
            usize::from(group.segments.len() > self.segments.capacity())
        );
        observe!(
            PositiveGrowths,
            usize::from(group.rules.len() > self.positive.capacity())
        );
        ensure_len(&mut self.segments, group.segments.len());
        ensure_len(&mut self.positive, group.rules.len());
        observe!(peak MaxSegmentSlots,self.segments.capacity());
        observe!(peak MaxPositiveSlots,self.positive.capacity());
    }

    #[inline]
    pub(super) fn result(&mut self, index: usize) -> &mut ResultSlot {
        ResultSlot::touch(&mut self.results, index, self.query_epoch)
    }

    #[inline]
    pub(super) fn is_vetoed(&self, index: usize) -> bool {
        self.results
            .get(index)
            .is_some_and(|state| state.epoch == self.query_epoch && state.vetoed)
    }

    #[inline]
    pub(super) fn record_veto(
        &mut self,
        segment: SegmentIndex,
        threshold: usize,
        rule: RuleIndex,
    ) -> bool {
        let vetoed = self.segments[segment.0].increment_until(self.view_epoch, threshold);
        if vetoed {
            observe!(VetoThresholds);
            self.result(rule.0).vetoed = true;
        }
        vetoed
    }

    pub(super) fn proof(&mut self, index: RuleIndex) {
        let result = self.result(index.0);
        if !result.proved {
            result.proved = true;
            observe!(CandidatePushes);
            self.candidates.push(index);
        }
    }

    #[inline]
    pub(super) fn positive_proof(
        &mut self,
        segment: &CompiledSegment,
        global: RuleIndex,
        threshold: usize,
    ) -> bool {
        if let Some(id) = segment.canonical_id {
            let index = id.index();
            ensure_len(&mut self.canonical, index + 1);
            if self.canonical[index] == self.query_epoch {
                return false;
            }
            self.canonical[index] = self.query_epoch;
            let count = self.aggregate_rules.entry_or_default(global.0);
            *count = (*count + 1).min(threshold);
            *count == threshold
        } else {
            self.positive[segment.local_rule.0].increment_until(self.view_epoch, threshold)
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/query/scratch.rs"]
mod tests;
