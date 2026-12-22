use super::{Group, LocalRuleIndex};
use crate::syntax::UNCONDITIONAL;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AnchorPlan {
    pub(crate) early_witness: bool,
    terms: Vec<usize>,
    pub(crate) checks: Vec<(usize, Box<str>)>,
    pub(crate) thresholds: Vec<usize>,
    rule_offsets: Vec<usize>,
    anchor_offsets: Vec<usize>,
    anchor_rules: Vec<LocalRuleIndex>,
}

impl AnchorPlan {
    pub(crate) const MAX_CHECKS: usize = 8;

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        size_of::<Self>()
            + self.checks.capacity() * size_of::<(usize, Box<str>)>()
            + self.checks.iter().map(|(_, s)| s.len()).sum::<usize>()
            + (self.terms.capacity()
                + self.thresholds.capacity()
                + self.rule_offsets.capacity()
                + self.anchor_offsets.capacity()
                + self.anchor_rules.capacity())
                * size_of::<usize>()
    }

    pub(crate) fn rule_terms(&self, rule: LocalRuleIndex) -> &[usize] {
        &self.terms[self.rule_offsets[rule.0]..self.rule_offsets[rule.0 + 1]]
    }
    pub(crate) fn anchored(&self, term: usize) -> &[LocalRuleIndex] {
        &self.anchor_rules[self.anchor_offsets[term]..self.anchor_offsets[term + 1]]
    }
}

impl Group {
    pub(super) fn anchor_plan(&self, parsed: &[Vec<crate::syntax::Segment>]) -> Option<AnchorPlan> {
        const MIN_FANOUT: usize = 64;
        let max_fanout = self.dispatch.iter().map(|range| range.len()).max()?;
        if max_fanout < MIN_FANOUT || self.literal_only() {
            return None;
        }
        let mut terms = vec![usize::MAX; self.segments.len()];
        let mut thresholds = Vec::with_capacity(self.dispatch.len());
        let mut frequency = vec![0usize; self.dispatch.len()];
        for (term, range) in self.dispatch.iter().enumerate() {
            let threshold = self.segments[self.subscribers[range.start].target].threshold;
            thresholds.push(threshold);
            for posting in &self.subscribers[range.clone()] {
                let segment = &self.segments[posting.target];
                debug_assert!(segment.canonical_id.is_none());
                if posting.guard != UNCONDITIONAL
                    || segment.threshold != threshold
                    || terms[posting.target] != usize::MAX
                {
                    return None;
                }
                terms[posting.target] = term;
                if !segment.negative {
                    frequency[term] += 1;
                }
            }
        }
        if terms.contains(&usize::MAX) {
            return None;
        }
        // Segments are constructed in local-rule order, positive before veto.
        let mut rule_offsets = Vec::with_capacity(self.rules.len() + 1);
        rule_offsets.push(0);
        let mut anchors = Vec::with_capacity(self.rules.len());
        let mut anchor_offsets = vec![0usize; self.dispatch.len() + 1];
        for segments in self.segments.chunk_by(|a, b| a.local_rule == b.local_rule) {
            let start = *rule_offsets.last()?;
            rule_offsets.push(start + segments.len());
            let positive = segments.iter().take_while(|s| !s.negative).count();
            // The first positive is already satisfied on nomination.
            let anchor = (start..start + positive).min_by_key(|&i| frequency[terms[i]])?;
            terms.swap(start, anchor);
            let term = terms[start];
            anchors.push(term);
            anchor_offsets[term + 1] += 1;
        }
        if anchor_offsets.iter().copied().max().unwrap_or(0) > max_fanout / 4 {
            return None;
        }
        for i in 1..anchor_offsets.len() {
            anchor_offsets[i] += anchor_offsets[i - 1];
        }
        let mut next = anchor_offsets.clone();
        let mut anchor_rules = vec![LocalRuleIndex(0); anchors.len()];
        let mut early_witness = false;
        for (id, term) in anchors.into_iter().enumerate() {
            anchor_rules[next[term]] = LocalRuleIndex(id);
            // Only a single positive with no pending veto is final on
            // nomination. Put such a witness first for constant-time checks.
            if rule_offsets[id + 1] - rule_offsets[id] == 1 {
                early_witness = true;
                anchor_rules.swap(anchor_offsets[term], next[term]);
            }
            next[term] += 1;
        }
        // Retain only a small shared vocabulary of secondary conditions.
        // On a folded scanner the view may not contain the literal bytes.
        let mut checks = Vec::new();
        if !self.ascii_folded {
            'rules: for offsets in rule_offsets.windows(2) {
                for &term in &terms[offsets[0] + 1..offsets[1]] {
                    if checks.iter().any(|&(id, _)| id == term) {
                        continue;
                    }
                    if checks.len() == AnchorPlan::MAX_CHECKS || thresholds[term] != 1 {
                        checks.clear();
                        break 'rules;
                    }
                    let segment = self.subscribers[self.dispatch[term].start].target;
                    let local = self.segments[segment].local_rule;
                    let word = &parsed[self.rule_index(local).0][segment - rule_offsets[local.0]]
                        .alternatives[0]
                        .literal;
                    checks.push((term, Box::from(word.as_str())));
                }
            }
        }
        Some(AnchorPlan {
            checks,
            early_witness,
            terms,
            thresholds,
            rule_offsets,
            anchor_offsets,
            anchor_rules,
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/anchors.rs"]
mod tests;
