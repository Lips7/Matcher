//! Earliest original-text proof selection for the fixed plan.

use std::collections::{BinaryHeap, HashMap};

use super::{PositionedMatch, origin::TextView, pattern::PatternKind, rule::RuleSet};

#[derive(Default)]
pub(super) struct PositionSearch {
    rules: HashMap<usize, RuleProof>,
}

impl PositionSearch {
    pub(super) fn record(&mut self, rules: &RuleSet, hit: PositionedHit, text: TextView<'_>) {
        let candidate = self.rules.entry(hit.rule).or_default();
        if candidate.vetoed {
            return;
        }

        let split = rules.info(hit.rule).and_count as usize;
        let counts = &rules.rule(hit.rule).segment_counts;
        let lane = &mut candidate.lanes[usize::from(hit.companion)];

        match hit.kind {
            PatternKind::And => {
                let segments = lane
                    .positive
                    .get_or_insert_with(|| (0..split).map(|_| SegmentProof::new()).collect());
                let origin = text.project(hit.start, hit.end);
                segments[hit.segment].record(origin, counts[hit.segment] as usize);
            }
            PatternKind::Not => {
                let counts_seen = lane
                    .negative
                    .get_or_insert_with(|| vec![0; counts.len() - split]);
                let seen = &mut counts_seen[hit.segment - split];
                *seen += 1;
                candidate.vetoed = *seen > counts[hit.segment].unsigned_abs() as usize;
            }
        }
    }

    pub(super) fn finish(self, rules: &RuleSet) -> Option<PositionedMatch<'_>> {
        let ((start, end, _, _), idx) = self
            .rules
            .into_iter()
            .filter(|(_, proof)| !proof.vetoed)
            .filter_map(|(idx, proof)| {
                let rule = rules.rule(idx);
                let (start, end) = proof
                    .lanes
                    .into_iter()
                    .filter_map(|lane| lane.interval(&rule.segment_counts))
                    .min()?;
                Some(((start, end, rule.process_type, rule.rule_id), idx))
            })
            .min_by_key(|&(key, _)| key)?;
        Some(PositionedMatch {
            result: rules.result_at(idx),
            start,
            end,
        })
    }
}

pub(super) struct PositionedHit {
    pub(super) rule: usize,
    pub(super) companion: bool,
    pub(super) kind: PatternKind,
    pub(super) segment: usize,
    pub(super) start: usize,
    pub(super) end: usize,
}

#[derive(Default)]
struct RuleProof {
    lanes: [ViewProof; 2],
    vetoed: bool,
}

#[derive(Default)]
struct ViewProof {
    positive: Option<Vec<SegmentProof>>,
    negative: Option<Vec<usize>>,
}

impl ViewProof {
    fn interval(self, counts: &[i32]) -> Option<(usize, usize)> {
        let mut first = (usize::MAX, usize::MAX);
        let mut required_end = 0;
        for (segment, &count) in self.positive?.into_iter().zip(counts) {
            first = first.min(segment.first);
            required_end = required_end.max(segment.threshold_end(count as usize)?);
        }
        Some((first.0, first.1.max(required_end)))
    }
}

struct SegmentProof {
    first: (usize, usize),
    min_end: usize,
    // A single-hit segment uses min_end and needs no queue.
    ends: BinaryHeap<usize>,
}

impl SegmentProof {
    fn new() -> Self {
        Self {
            first: (usize::MAX, usize::MAX),
            min_end: usize::MAX,
            ends: BinaryHeap::new(),
        }
    }

    fn record(&mut self, interval: (usize, usize), count: usize) {
        self.first = self.first.min(interval);
        if count == 1 {
            self.min_end = self.min_end.min(interval.1);
        } else if self.ends.len() < count {
            self.ends.push(interval.1);
        } else if let Some(mut max) = self.ends.peek_mut()
            && interval.1 < *max
        {
            *max = interval.1;
        }
    }

    fn threshold_end(&self, count: usize) -> Option<usize> {
        if count == 1 {
            (self.min_end != usize::MAX).then_some(self.min_end)
        } else if self.ends.len() == count {
            self.ends.peek().copied()
        } else {
            None
        }
    }
}
