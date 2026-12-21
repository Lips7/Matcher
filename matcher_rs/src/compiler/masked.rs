//! Rule masks for a single view with up to three positive segments per rule.
use std::ops::ControlFlow;

use super::Group;
use crate::{search::Index, syntax::UNCONDITIONAL};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RuleMasks {
    /// Indexed by pattern ID. The fourth lane contains all veto subscribers.
    patterns: Vec<[u64; 4]>,
    initial: [u64; 3],
    no_veto: u64,
}

impl RuleMasks {
    /// Return proven local rule bits. Existence queries may stop at the
    /// first irrevocable proof, before all other rules have been resolved.
    pub(crate) fn prove<const EXISTS: bool>(&self, index: &Index, view: &str) -> u64 {
        let mut masks = [self.initial[0], self.initial[1], self.initial[2], 0];
        let found = index.occurrences(view, |term, _| {
            let hit = self.patterns[term];
            masks[0] |= hit[0];
            masks[1] |= hit[1];
            masks[2] |= hit[2];
            masks[3] |= hit[3];
            // A veto-free rule is final as soon as its positive lanes agree.
            if EXISTS && self.no_veto != 0 {
                let proved = masks[0] & masks[1] & masks[2] & self.no_veto;
                if proved != 0 {
                    return ControlFlow::Break(proved);
                }
            }
            ControlFlow::Continue(())
        });
        match found {
            ControlFlow::Break(proved) => proved,
            ControlFlow::Continue(()) => masks[0] & masks[1] & masks[2] & !masks[3],
        }
    }

    pub(super) fn heap_bytes(&self) -> usize {
        size_of::<Self>() + self.patterns.capacity() * size_of::<[u64; 4]>()
    }
}

impl Group {
    pub(super) fn rule_masks(&self) -> Option<RuleMasks> {
        let n = self.rules.len();
        if !(4..=64).contains(&n) || self.segments.is_empty() {
            return None;
        }
        // Segments are contiguous by local rule, with positives before vetoes.
        // A segment's alternatives all receive the same mask lane.
        let mut lanes = Vec::with_capacity(self.segments.len());
        let mut initial = [0u64; 3];
        let mut veto = 0u64;
        for segments in self.segments.chunk_by(|a, b| a.local_rule == b.local_rule) {
            let bit = 1u64 << segments[0].local_rule;
            let mut positives = 0;
            for segment in segments {
                if segment.threshold != 1 || segment.canonical_id.is_some() {
                    return None;
                }
                if segment.negative {
                    veto |= bit;
                    lanes.push(3);
                } else {
                    if positives == 3 {
                        return None;
                    }
                    lanes.push(positives);
                    positives += 1;
                }
            }
            if positives == 0 {
                return None;
            }
            for mask in &mut initial[positives..] {
                *mask |= bit;
            }
        }
        if veto == 0 {
            return None;
        }
        let mut patterns = Vec::with_capacity(self.dispatch.len());
        for postings in &self.dispatch {
            let mut masks = [0u64; 4];
            for posting in &self.subscribers[postings.clone()] {
                if posting.guard != UNCONDITIONAL {
                    return None;
                }
                let segment = &self.segments[posting.target];
                masks[lanes[posting.target]] |= 1u64 << segment.local_rule;
            }
            patterns.push(masks);
        }
        let valid = u64::MAX >> (64 - n);
        Some(RuleMasks {
            patterns,
            initial,
            no_veto: valid & !veto,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use crate::{
        ProcessType, SimpleMatcher,
        compiler::{Compiled, RuleSpec},
    };

    fn compile(words: &[String]) -> Compiled {
        Compiled::build(
            words
                .iter()
                .enumerate()
                .map(|(id, word)| RuleSpec {
                    process_type: ProcessType::NONE,
                    id: id as u32,
                    expression: Cow::Owned(word.clone()),
                })
                .collect(),
        )
        .unwrap()
    }

    fn words(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("p{i:02}&q{i:02}~v{i:02}")).collect()
    }

    #[test]
    fn masked_limits_and_priorities() {
        assert!(compile(&words(3)).rule_masks().is_none());
        assert!(compile(&words(4)).rule_masks().is_some());
        assert!(compile(&words(64)).rule_masks().is_some());
        assert!(compile(&words(65)).rule_masks().is_none());
        let direct = (0..4).map(|i| format!("p{i}&q{i}")).collect::<Vec<_>>();
        assert!(compile(&direct).direct_proofs());
        let anchored = (0..64)
            .map(|i| format!("common&tag{i:02}~blocked"))
            .collect::<Vec<_>>();
        assert!(compile(&anchored).anchor_plan().is_some());
        let mut invalid = words(4);
        for expr in ["a&b&c&d~x", "a&a~x", r"\ba\b&b~x"] {
            invalid[0] = expr.to_owned();
            assert!(compile(&invalid).rule_masks().is_none(), "{expr}");
        }
    }

    // These expressions have distinct segments and no boundary constraints.
    // The oracle checks each segment directly against the original text.
    fn satisfied(expr: &str, text: &str) -> bool {
        let mut parts = expr.split('~');
        let positives = parts.next().unwrap();
        let hit = |segment: &str| segment.split('|').any(|word| text.contains(word));
        positives.split('&').all(hit) && !parts.any(hit)
    }

    #[test]
    fn masked_matches_oracle() {
        let rules = [
            "a|ab&a|bc~bad",
            "ab&bc&c~stop~bad",
            "a&b~ab",
            "b|bc&c",
            "ab&c~stop",
            "abc&bc~bad",
        ];
        let compiled = compile(&rules.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(compiled.rule_masks().is_some());
        let matcher = rules
            .iter()
            .enumerate()
            .fold(SimpleMatcher::builder(), |b, (i, s)| {
                b.add_word(ProcessType::NONE, i as u32, *s)
            })
            .build()
            .unwrap();
        for text in [
            "",
            "x",
            "a",
            "ab",
            "abc",
            "abc bad",
            "abc stop",
            "abc bad stop",
            "a b c",
            "bc",
            "ab ab ab",
            "zabcx",
            "bad abc",
        ] {
            let expected: Vec<_> = rules
                .iter()
                .enumerate()
                .filter(|(_, rule)| satisfied(rule, text))
                .map(|(id, _)| id as u32)
                .collect();
            let all = matcher.process(text);
            let mut actual: Vec<_> = all.iter().map(|r| r.word_id).collect();
            actual.sort_unstable();
            assert_eq!(actual, expected, "{text}");
            assert_eq!(matcher.is_match(text), !expected.is_empty());
            assert_eq!(matcher.find_match(text).is_some(), !expected.is_empty());
            if let Some(first) = matcher.find_first_match(text) {
                assert!(all.contains(&first.result));
                assert!(text.get(first.start..first.end).is_some());
            } else {
                assert!(expected.is_empty());
            }
            let mut output = Vec::new();
            matcher.process_into(text, &mut output);
            matcher.process_into(text, &mut output);
            assert_eq!(output.len(), 2 * expected.len());
        }
    }

    #[test]
    fn masked_high_bit_and_veto() {
        let rules = words(64);
        assert!(compile(&rules).rule_masks().is_some());
        let matcher = rules
            .iter()
            .enumerate()
            .fold(SimpleMatcher::builder(), |b, (i, s)| {
                b.add_word(ProcessType::NONE, i as u32, s)
            })
            .build()
            .unwrap();
        let ids = |text| {
            let mut ids: Vec<_> = matcher.process(text).iter().map(|r| r.word_id).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(ids("p63 q63"), [63]);
        assert!(ids("p63 q63 v63").is_empty());
        assert_eq!(ids("p00 q00 p63 q63 v00"), [63]);
    }
}
