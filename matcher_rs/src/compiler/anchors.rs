//! For high fanout, record each literal once and visit a rule only after
//! its least-shared required term occurs. Keep both directions contiguous.

use super::Group;
use crate::syntax::UNCONDITIONAL;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AnchorPlan {
    terms: Vec<usize>,
    rule_offsets: Vec<usize>,
    anchor_offsets: Vec<usize>,
    anchor_rules: Vec<usize>,
}

impl AnchorPlan {
    pub(super) fn heap_bytes(&self) -> usize {
        size_of::<Self>()
            + (self.terms.capacity()
                + self.rule_offsets.capacity()
                + self.anchor_offsets.capacity()
                + self.anchor_rules.capacity())
                * size_of::<usize>()
    }

    pub(crate) fn term_count(&self) -> usize {
        self.anchor_offsets.len() - 1
    }

    pub(crate) fn rule_terms(&self, rule: usize) -> &[usize] {
        &self.terms[self.rule_offsets[rule]..self.rule_offsets[rule + 1]]
    }
    pub(crate) fn anchored(&self, term: usize) -> &[usize] {
        &self.anchor_rules[self.anchor_offsets[term]..self.anchor_offsets[term + 1]]
    }
}

impl Group {
    /// Choose one selective positive literal per rule.
    pub(super) fn anchor_plan(&self) -> Option<AnchorPlan> {
        const MIN_FANOUT: usize = 64;
        // The only caller has a single general group with vetoes. Reject
        // low fanout before allocating any compilation workspace.
        let max_fanout = self.dispatch.iter().map(|range| range.len()).max()?;
        if max_fanout < MIN_FANOUT {
            return None;
        }
        let mut terms = vec![usize::MAX; self.segments.len()];
        let mut frequency = vec![0usize; self.dispatch.len()];
        for (term, range) in self.dispatch.iter().enumerate() {
            for posting in &self.subscribers[range.clone()] {
                let segment = &self.segments[posting.target];
                if posting.guard != UNCONDITIONAL
                    || segment.threshold != 1
                    || segment.canonical_id.is_some()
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
            let &term = terms[start..start + positive]
                .iter()
                .min_by_key(|&&t| frequency[t])?;
            anchors.push(term);
            anchor_offsets[term + 1] += 1;
        }
        // The auxiliary index must reduce worst-case fanout by at least 4x.
        if anchor_offsets.iter().copied().max().unwrap_or(0) > max_fanout / 4 {
            return None;
        }
        for i in 1..anchor_offsets.len() {
            anchor_offsets[i] += anchor_offsets[i - 1];
        }
        let mut next = anchor_offsets.clone();
        let mut anchor_rules = vec![0; anchors.len()];
        for (id, term) in anchors.into_iter().enumerate() {
            anchor_rules[next[term]] = id;
            next[term] += 1;
        }
        Some(AnchorPlan {
            terms,
            rule_offsets,
            anchor_offsets,
            anchor_rules,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{Matcher, Transform};

    fn dictionary(extra: &str) -> Matcher {
        let builder = (0..128).fold(Matcher::builder(), |builder, i| {
            builder.add_rule(
                i + 10,
                Transform::NORMALIZE,
                format!("common&tag{i:03}~blocked"),
            )
        });
        builder
            .add_rule(3, Transform::NORMALIZE, extra)
            .build()
            .unwrap()
    }

    #[test]
    fn verify_candidates_after_all_evidence_including_late_vetoes() {
        let matcher = dictionary("common&other~tag001");
        assert!(matcher.compiled.anchor_plan().is_some());
        for (text, expected) in [
            ("tag001 TAG001 common other tag002", &[11, 12][..]),
            ("common tag001 blocked", &[]),
            ("other common tag002", &[3, 12]),
            ("common blocked other", &[3]),
            ("tag002", &[]),
            ("common tag001", &[11]),
        ] {
            let mut ids: Vec<_> = matcher.find_all(text).into_iter().map(|h| h.id).collect();
            ids.sort_unstable();
            assert_eq!(ids, expected);
            assert_eq!(matcher.is_match(text), !expected.is_empty());
            assert_eq!(matcher.find(text).is_some(), !expected.is_empty());
            let any = matcher.find_any(text);
            assert_eq!(any.is_some(), !expected.is_empty());
            if let Some(hit) = any {
                assert!(expected.contains(&hit));
            }
        }
    }

    #[test]
    fn anchored_results_ignore_prior_matcher_vetoes() {
        let other = Matcher::builder()
            .add_rule(1, Transform::NONE, "common~blocked")
            .build()
            .unwrap();
        let matcher = dictionary("common&other~tag001");
        // Reuse the same thread's scratch. The first local rule was vetoed
        // by the previous matcher, but this scan has its own final evidence.
        assert!(other.match_ids("common blocked").is_empty());
        assert_eq!(matcher.find_any("common other").unwrap(), 3);
        assert_eq!(matcher.match_ids("common other")[0], 3);
        assert!(matcher.match_ids("common").is_empty());
    }

    #[test]
    fn positional_anchors_project_and_rank_surviving_rules() {
        let matcher = dictionary("common&other~tag001");
        // Both proofs start at the same source offset. The earlier end wins,
        // even though the corresponding rule has the larger ID.
        let text = "🙂ＣＯＭＭＯＮ TAG002 other tag002";
        let first = matcher.find(text).unwrap();
        assert_eq!(first.id, 12);
        assert_eq!(&text[first.start..first.end], "ＣＯＭＭＯＮ TAG002");
        let late = format!("{text} blocked");
        let other = matcher.find(&late).unwrap();
        assert_eq!(other.id, 3);
        assert_eq!(&late[other.start..other.end], "ＣＯＭＭＯＮ TAG002 other");
        assert!(matcher.find(&format!("{late} tag001")).is_none());
    }

    #[test]
    fn guarded_alternative_and_repeated_segments_use_regular_evidence() {
        for expression in ["common&other|else", "common&other&other", r"common&\bother"] {
            assert!(dictionary(expression).compiled.anchor_plan().is_none());
        }
    }
}
