use super::{CompiledSegment, LocalRuleIndex, Subscriber};
use crate::{search::IdScan, syntax::UNCONDITIONAL};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AnchorPlan {
    pub(crate) witness: IdScan,
    terms: Vec<usize>,
    pub(crate) checks: Vec<(usize, Box<str>)>,
    pub(crate) thresholds: Vec<u32>,
    rule_offsets: Vec<usize>,
    anchor_offsets: Vec<usize>,
    anchor_rules: Vec<LocalRuleIndex>,
}

impl AnchorPlan {
    pub(super) const MIN_FANOUT: usize = 4;
    pub(crate) const MAX_CHECKS: usize = 8;

    pub(crate) fn rule_terms(&self, rule: LocalRuleIndex) -> &[usize] {
        &self.terms[self.rule_offsets[rule.0]..self.rule_offsets[rule.0 + 1]]
    }
    pub(crate) fn anchored(&self, term: usize) -> &[LocalRuleIndex] {
        &self.anchor_rules[self.anchor_offsets[term]..self.anchor_offsets[term + 1]]
    }
}

impl AnchorPlan {
    pub(super) fn build(
        rule_count: usize,
        segments: &[CompiledSegment],
        postings: &[(&str, Subscriber)],
        distinct: usize,
        max_fanout: usize,
    ) -> Option<Self> {
        let anchor_limit = max_fanout / Self::MIN_FANOUT;
        // Every segment owns at least one posting. Anchors need exactly one.
        if anchor_limit == 0 || postings.len() != segments.len() {
            return None;
        }
        let mut terms = vec![usize::MAX; segments.len()];
        let mut thresholds = Vec::with_capacity(distinct);
        let mut frequency = vec![0usize; distinct];
        for (term, row) in postings.chunk_by(|a, b| a.0 == b.0).enumerate() {
            let threshold = segments[row[0].1.target].threshold;
            thresholds.push(threshold);
            for &(_, posting) in row {
                let segment = &segments[posting.target];
                if posting.guard != UNCONDITIONAL || segment.threshold != threshold {
                    return None;
                }
                terms[posting.target] = term;
                if !segment.negative {
                    frequency[term] += 1;
                }
            }
        }
        // Segments are constructed in local-rule order, positive before veto.
        let mut rule_offsets = Vec::with_capacity(rule_count + 1);
        rule_offsets.push(0);
        let mut anchor_offsets = vec![0usize; distinct + 1];
        let mut witness = IdScan::Buffered;
        for segments in segments.chunk_by(|a, b| a.local_rule == b.local_rule) {
            let start = *rule_offsets.last()?;
            rule_offsets.push(start + segments.len());
            let positive = segments.iter().take_while(|s| !s.negative).count();
            if positive == segments.len() {
                witness = IdScan::Progressive;
            }
            // The first positive is already satisfied on nomination.
            let anchor = (start..start + positive).min_by_key(|&i| frequency[terms[i]])?;
            terms.swap(start, anchor);
            let term = terms[start];
            anchor_offsets[term + 1] += 1;
            if anchor_offsets[term + 1] > anchor_limit {
                return None;
            }
        }
        for i in 1..anchor_offsets.len() {
            anchor_offsets[i] += anchor_offsets[i - 1];
        }
        let mut next = frequency;
        next.copy_from_slice(&anchor_offsets[..distinct]);
        let mut anchor_rules = vec![LocalRuleIndex(0); rule_count];
        for (id, offsets) in rule_offsets.windows(2).enumerate() {
            let term = terms[offsets[0]];
            anchor_rules[next[term]] = LocalRuleIndex(id);
            // Only a single positive with no pending veto is final on
            // nomination. Put such a witness first for constant-time checks.
            if offsets[1] - offsets[0] == 1 {
                witness = IdScan::Immediate;
                anchor_rules.swap(anchor_offsets[term], next[term]);
            }
            next[term] += 1;
        }
        Some(AnchorPlan {
            checks: Vec::new(),
            witness,
            terms,
            thresholds,
            rule_offsets,
            anchor_offsets,
            anchor_rules,
        })
    }
    // Prefix verification is useful only with a small shared vocabulary.
    pub(super) fn build_checks(&mut self, literals: &[&str]) {
        for offsets in self.rule_offsets.windows(2) {
            for &term in &self.terms[offsets[0] + 1..offsets[1]] {
                if self.checks.iter().any(|&(id, _)| id == term) {
                    continue;
                }
                if self.checks.len() == Self::MAX_CHECKS || self.thresholds[term] != 1 {
                    self.checks.clear();
                    return;
                }
                self.checks.push((term, Box::from(literals[term])));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/anchors.rs"]
mod tests;
