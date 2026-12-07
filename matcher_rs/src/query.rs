//! Query-specific evidence and scratch storage.

mod literals;
mod slots;

use std::{
    collections::{BinaryHeap, HashMap},
    ops::ControlFlow,
};

pub(crate) use literals::LiteralBits;
use slots::Slots;
#[cfg(feature = "_bench")]
pub(crate) use slots::Sparse;
pub(crate) use slots::{Dense, Storage};

use crate::{
    PositionedMatch, RuleMatch,
    compiler::{ALL_GUARDS_ACCEPT_CLASS, Compiled, Group},
    views::ProcessType,
};

#[derive(Default)]
struct ResultSlot {
    epoch: u32,
    proved: bool,
    vetoed: bool,
    range: Option<(usize, usize)>,
}

impl ResultSlot {
    fn begin(&mut self, epoch: u32) {
        if self.epoch != epoch {
            *self = Self {
                epoch,
                ..Self::default()
            };
        }
    }
}

#[derive(Default)]
struct Count {
    epoch: u32,
    value: usize,
}

impl Count {
    fn increment_until(&mut self, epoch: u32, threshold: usize) -> bool {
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

pub(crate) struct Scratch<S: Storage> {
    query_epoch: u32,
    view_epoch: u32,
    results: S::Slots<ResultSlot>,
    candidates: Vec<usize>,
    segments: S::Slots<Count>,
    positive: S::Slots<Count>,
    facts: S::Slots<Count>,
    fact_epoch: u32,
    positions: HashMap<usize, SegmentPosition>,
    position_ranks: HashMap<usize, ViewRank>,
}

impl<S: Storage> Scratch<S> {
    pub(crate) fn new() -> Self {
        Self {
            query_epoch: 0,
            view_epoch: 0,
            results: S::Slots::default(),
            candidates: Vec::new(),
            segments: S::Slots::default(),
            positive: S::Slots::default(),
            facts: S::Slots::default(),
            fact_epoch: 0,
            positions: HashMap::new(),
            position_ranks: HashMap::new(),
        }
    }

    fn start(&mut self, count: usize) {
        self.query_epoch = self.query_epoch.wrapping_add(1);
        if self.query_epoch == 0 {
            self.results.clear();
            self.query_epoch = 1;
        }
        self.results.begin(count);
        self.candidates.clear();
        if self.candidates.capacity() > S::RETAIN_LIMIT {
            self.candidates = Vec::new();
        }
        if self.positions.capacity() > S::RETAIN_LIMIT {
            self.positions = HashMap::new();
        }
        if self.position_ranks.capacity() > S::RETAIN_LIMIT {
            self.position_ranks = HashMap::new();
        }
    }

    fn view(&mut self, group: &Group) {
        self.view_epoch = self.view_epoch.wrapping_add(1);
        if self.view_epoch == 0 {
            self.segments.clear();
            self.positive.clear();
            self.view_epoch = 1;
        }
        self.segments.begin(group.segments.len());
        self.positive.begin(group.rules.len());
    }

    #[inline]
    fn result(&mut self, index: usize) -> &mut ResultSlot {
        let result = self.results.at(index);
        result.begin(self.query_epoch);
        result
    }

    #[inline]
    fn is_vetoed(&self, index: usize) -> bool {
        self.results
            .get(index)
            .is_some_and(|state| state.epoch == self.query_epoch && state.vetoed)
    }

    fn proof(&mut self, index: usize) {
        let result = self.result(index);
        if !result.proved {
            result.proved = true;
            self.candidates.push(index);
        }
    }
}

#[cfg(feature = "_bench")]
impl Scratch<Dense> {
    pub(crate) fn discard_large(&mut self) {
        const RETAINED_SLOTS: usize = 32_768;
        if self.results.capacity() > RETAINED_SLOTS
            || self.segments.capacity() > RETAINED_SLOTS
            || self.positive.capacity() > RETAINED_SLOTS
            || self.facts.capacity() > RETAINED_SLOTS
            || self.candidates.capacity() > RETAINED_SLOTS
            || self.positions.capacity() > RETAINED_SLOTS
            || self.position_ranks.capacity() > RETAINED_SLOTS
        {
            *self = Self::new();
        }
    }
}

impl Compiled {
    pub(crate) fn any<'a, S: Storage>(
        &'a self,
        text: &str,
        scratch: &mut Scratch<S>,
    ) -> Option<RuleMatch<'a>> {
        if let [group] = self.groups.as_slice()
            && group.single_literal_proof(text.len())
        {
            return self.indexes[group.index]
                .is_match_in_view(group.pipeline, text)
                .then(|| self.rules[group.rules[0]].matching());
        }
        scratch.start(self.rules.len());
        if let ControlFlow::Break(witness) = self.search::<S, true>(text, scratch) {
            return Some(self.rules[witness].matching());
        }
        scratch
            .candidates
            .iter()
            .copied()
            .find(|&idx| !scratch.is_vetoed(idx))
            .map(|idx| self.rules[idx].matching())
    }

    pub(crate) fn all<'a, S: Storage>(
        &'a self,
        text: &str,
        scratch: &mut Scratch<S>,
        output: &mut Vec<RuleMatch<'a>>,
    ) {
        if let [group] = self.groups.as_slice()
            && group.single_literal_proof(text.len())
        {
            if self.indexes[group.index].is_match_in_view(group.pipeline, text) {
                output.extend(group.rules.iter().map(|&rule| self.rules[rule].matching()));
            }
            return;
        }
        if let [group] = self.groups.as_slice()
            && let Some(guards) = group.guarded_single_literal()
        {
            let view = group.pipeline.apply(text);
            let classes = group.observed_guard_classes(&self.indexes[group.index], &view);
            if classes & ALL_GUARDS_ACCEPT_CLASS != 0 {
                output.extend(group.rules.iter().map(|&rule| self.rules[rule].matching()));
                return;
            }
            if classes == 0 {
                return;
            }
            output.extend(
                group
                    .rules
                    .iter()
                    .zip(guards)
                    .filter(|(_, guard)| *guard & classes != 0)
                    .map(|(&rule, _)| self.rules[rule].matching()),
            );
            return;
        }
        scratch.start(self.rules.len());
        let _ = self.search::<S, false>(text, scratch);
        output.extend(
            scratch
                .candidates
                .iter()
                .copied()
                .filter(|&idx| !scratch.is_vetoed(idx))
                .map(|idx| self.rules[idx].matching()),
        );
    }

    fn search<S: Storage, const EXISTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch<S>,
    ) -> ControlFlow<usize> {
        // A short input has little opportunity to repeat a high-fanout
        // occurrence. Choose the direct path before touching fact scratch.
        const MIN_FACT_INPUT: usize = 64;
        if !self.has_shared_facts || text.len() < MIN_FACT_INPUT {
            return self.search_inner::<S, EXISTS, false>(text, scratch, &mut S::Slots::default());
        }
        let mut facts = std::mem::take(&mut scratch.facts);
        let result = self.search_inner::<S, EXISTS, true>(text, scratch, &mut facts);
        scratch.facts = facts;
        result
    }

    fn search_inner<S: Storage, const EXISTS: bool, const FACTS: bool>(
        &self,
        text: &str,
        scratch: &mut Scratch<S>,
        facts: &mut S::Slots<Count>,
    ) -> ControlFlow<usize> {
        for group in &self.groups {
            if group.single_literal_proof(text.len()) {
                if self.indexes[group.index].is_match_in_view(group.pipeline, text) {
                    if EXISTS {
                        return ControlFlow::Break(group.rules[0]);
                    }
                    for &rule in &group.rules {
                        scratch.proof(rule);
                    }
                }
                continue;
            }
            let view = group.pipeline.apply(text);
            if view.is_empty() {
                continue;
            }
            scratch.view(group);
            let epoch = if !FACTS || group.fact_limits.is_empty() {
                None
            } else {
                scratch.fact_epoch = scratch.fact_epoch.wrapping_add(1);
                if scratch.fact_epoch == 0 {
                    facts.clear();
                    scratch.fact_epoch = 1;
                }
                facts.begin(group.fact_limits.len());
                Some(scratch.fact_epoch)
            };
            let update = |segment_id: usize, _: &std::ops::Range<usize>| {
                let segment = &group.segments[segment_id];
                if !scratch
                    .segments
                    .at(segment_id)
                    .increment_until(scratch.view_epoch, segment.threshold)
                {
                    return ControlFlow::Continue(());
                }
                let global = group.rules[segment.local_rule];
                if segment.negative {
                    scratch.result(global).vetoed = true;
                } else if scratch
                    .positive
                    .at(segment.local_rule)
                    .increment_until(scratch.view_epoch, self.rules[global].positive)
                {
                    if EXISTS && !self.rules[global].has_negative {
                        return ControlFlow::Break(global);
                    }
                    scratch.proof(global);
                }
                ControlFlow::Continue(())
            };
            if let Some(epoch) = epoch {
                group.visit_facts(
                    &self.indexes[group.index],
                    &view,
                    |idx, limit| {
                        let fact = facts.at(idx);
                        if fact.epoch == epoch && fact.value >= limit {
                            return true;
                        }
                        fact.increment_until(epoch, limit);
                        false
                    },
                    update,
                )?;
            } else {
                group.visit(&self.indexes[group.index], &view, update)?;
            }
        }
        ControlFlow::Continue(())
    }

    pub(crate) fn first<'a, S: Storage>(
        &'a self,
        text: &str,
        scratch: &mut Scratch<S>,
    ) -> Option<PositionedMatch<'a>> {
        if let [group] = self.groups.as_slice()
            && group.pipeline == ProcessType::NONE
            && group.single_literal_proof(text.len())
        {
            return self.indexes[group.index].first_literal(text).map(|range| {
                PositionedMatch {
                    // One raw view, one literal, and no pending veto.
                    // The first compiled rule wins the positional tie.
                    rule: self.rules[group.rules[0]].matching(),
                    range,
                }
            });
        }
        scratch.start(self.rules.len());
        for group in &self.groups {
            let view = group.pipeline.projected(text);
            if view.text.is_empty() {
                continue;
            }
            scratch.view(group);
            scratch.positions.clear();
            scratch.position_ranks.clear();
            let _: ControlFlow<()> = group.visit(
                &self.indexes[group.index],
                &view.text,
                |segment_id, span| {
                    let segment = &group.segments[segment_id];
                    let global = group.rules[segment.local_rule];
                    if !scratch.is_vetoed(global) {
                        if segment.negative {
                            if scratch
                                .segments
                                .at(segment_id)
                                .increment_until(scratch.view_epoch, segment.threshold)
                            {
                                scratch.result(global).vetoed = true;
                            }
                        } else {
                            let source = view.original(span.clone());
                            scratch
                                .positions
                                .entry(segment_id)
                                .or_default()
                                .record((source.start, source.end), segment.threshold);
                        }
                    }
                    ControlFlow::Continue(())
                },
            );
            for (segment_id, proof) in scratch.positions.drain() {
                let segment = &group.segments[segment_id];
                if let Some(end) = proof.required_end(segment.threshold) {
                    let rank = scratch
                        .position_ranks
                        .entry(segment.local_rule)
                        .or_default();
                    let earliest = proof.first.expect("satisfied segment has evidence");
                    rank.first = Some(rank.first.map_or(earliest, |current| current.min(earliest)));
                    rank.threshold_end = rank.threshold_end.max(end);
                    rank.satisfied += 1;
                }
            }
            for (&local, rank) in &scratch.position_ranks {
                let global = group.rules[local];
                if rank.satisfied != self.rules[global].positive {
                    continue;
                }
                let (start, first_end) = rank.first.expect("rules require positive evidence");
                let range = (start, first_end.max(rank.threshold_end));
                let slot = scratch.results.at(global);
                slot.begin(scratch.query_epoch);
                if slot.range.is_none() {
                    scratch.candidates.push(global);
                }
                slot.range = Some(slot.range.map_or(range, |previous| previous.min(range)));
            }
        }

        scratch
            .candidates
            .iter()
            .copied()
            .filter(|&idx| !scratch.is_vetoed(idx))
            .map(|idx| {
                let rule = self.rules[idx].matching();
                let (start, end) = scratch
                    .results
                    .get(idx)
                    .and_then(|slot| slot.range)
                    .expect("positioned candidate has a range");
                PositionedMatch {
                    rule,
                    range: start..end,
                }
            })
            .min_by_key(|hit| {
                (
                    hit.range.start,
                    hit.range.end,
                    hit.rule.process_type.bits(),
                    hit.rule.id,
                )
            })
    }
}

#[derive(Default)]
struct ViewRank {
    first: Option<(usize, usize)>,
    threshold_end: usize,
    satisfied: usize,
}

/// Only the smallest end offsets can improve the end of a proof. Keep at
/// most threshold of them, plus the hit that starts earliest.
#[derive(Default)]
struct SegmentPosition {
    first: Option<(usize, usize)>,
    single_end: Option<usize>,
    ends: BinaryHeap<usize>,
}

impl SegmentPosition {
    fn record(&mut self, interval: (usize, usize), threshold: usize) {
        self.first = Some(
            self.first
                .map_or(interval, |earliest| earliest.min(interval)),
        );
        if threshold == 1 {
            self.single_end = Some(
                self.single_end
                    .map_or(interval.1, |end| end.min(interval.1)),
            );
        } else if self.ends.len() < threshold {
            self.ends.push(interval.1);
        } else if let Some(mut max) = self.ends.peek_mut()
            && interval.1 < *max
        {
            *max = interval.1;
        }
    }

    fn required_end(&self, threshold: usize) -> Option<usize> {
        if threshold == 1 {
            self.single_end
        } else if self.ends.len() == threshold {
            self.ends.peek().copied()
        } else {
            None
        }
    }
}
