//! Positional queries over unconditional literals.

use std::ops::{ControlFlow, Range};

use super::PREFIX_BYTES;
use crate::{
    PositionedMatch,
    compiler::{Compiled, Group, PackedRules},
    search::{Index, NormalizeScan},
    views::{ProcessType, Projected},
};

#[inline(never)]
fn first_plain<'a>(
    index: &Index,
    rules: &'a PackedRules,
    text: &str,
) -> Option<PositionedMatch<'a>> {
    index
        .earliest_pattern(text)
        .map(|(start, end, id)| PositionedMatch {
            result: rules.matching(id),
            start,
            end,
        })
}

fn with_projection<R>(
    pipeline: ProcessType,
    text: &str,
    visit: impl FnOnce(&Projected<'_>) -> R,
) -> R {
    if pipeline == ProcessType::NONE {
        return visit(&pipeline.projected(text));
    }
    crate::SCRATCH.with_borrow_mut(|scratch| {
        let view = pipeline.projected_with(text, &mut scratch.projection);
        let result = visit(&view);
        view.recycle(&mut scratch.projection);
        result
    })
}

fn positional_literal_range(
    index: &Index,
    pipeline: ProcessType,
    text: &str,
) -> Option<Range<usize>> {
    if pipeline == ProcessType::NONE {
        return index.first_literal(text);
    }
    if pipeline == ProcessType::NORMALIZE {
        return match index.normalize_scan(text) {
            NormalizeScan::Found(range) => Some(range),
            NormalizeScan::Miss => None,
            NormalizeScan::Resume(start) => positional_view_range(index, pipeline, &text[start..])
                .map(|range| start + range.start..start + range.end),
        };
    }
    if pipeline == ProcessType::DELETE && text.len() > PREFIX_BYTES {
        let (base, suffix, needle) = index.literal_start(text)?;
        if suffix.as_bytes().starts_with(needle) {
            return Some(base..base + needle.len());
        }
        // The suffix may contain an earlier match formed across deletions.
        return positional_view_range(index, pipeline, suffix)
            .map(|span| base + span.start..base + span.end);
    }
    positional_view_range(index, pipeline, text)
}

fn positional_view_range(index: &Index, pipeline: ProcessType, text: &str) -> Option<Range<usize>> {
    if text.len() <= PREFIX_BYTES || (!pipeline.one_stage() && text.len() < 8 * 1024) {
        // Variant normalization performs better with the projected identity
        // path.
        if pipeline.one_stage() && pipeline != ProcessType::VARIANT_NORM {
            return pipeline.with_literal_view(text, |view| {
                let span = index.first_literal(view)?;
                Some(if std::ptr::eq(view, text) {
                    span
                } else {
                    let mut resolve = pipeline.source_ranges(text);
                    resolve(span)
                })
            });
        }
        return with_projection(pipeline, text, |view| {
            index
                .first_literal(&view.text)
                .map(|span| view.original(span))
        });
    }
    let end = text.floor_char_boundary(PREFIX_BYTES);
    let mut prefix = pipeline.projected(&text[..end]);
    if let Some(span) = index.first_literal(&prefix.text) {
        return Some(prefix.original(span));
    }
    if pipeline == ProcessType::DELETE && !index.is_delete_literal_possible(text) {
        return None;
    }
    if !prefix.has_identity_offsets() && index.can_chunk_literal(pipeline, text) {
        return index.chunked_literal_range(pipeline, text);
    }
    if pipeline.one_stage() {
        prefix.resume_one_stage(pipeline, text, end);
        index
            .first_literal(&prefix.text)
            .map(|span| prefix.original(span))
    } else {
        let view = pipeline.projected(text);
        index
            .first_literal(&view.text)
            .map(|span| view.original(span))
    }
}

// Share one hot loop between full and prefix scans.
#[inline(never)]
pub(in crate::query) fn visit_first_literal(
    group: &Group,
    view: &Projected<'_>,
    best: &mut Option<(Range<usize>, usize)>,
) {
    if group.pipeline == ProcessType::NONE {
        if let Some((start, end, pattern)) = group.index.earliest_pattern(&view.text) {
            let id = group.first_subscriber(pattern);
            if best
                .as_ref()
                .is_none_or(|(p, r)| (start, end, id) < (p.start, p.end, *r))
            {
                *best = Some((start..end, id));
            }
        }
        return;
    }
    let identity = view.has_identity_offsets();
    let stop_at_first = identity && group.index.equal_width_automaton();
    let max_len = group.index.max_pattern_len();
    let _: ControlFlow<()> = group.visit_literal_hits(&view.text, |hit, span| {
        // Subscribers are compiled in canonical rule order.
        let id = hit
            .rules()
            .next()
            .expect("an indexed literal serves a rule");
        let at_start = span.start == 0;
        let end = span.end;
        let range = view.original(span);
        if best.as_ref().is_none_or(|(prior, rule)| {
            (range.start, range.end, id) < (prior.start, prior.end, *rule)
        }) {
            *best = Some((range, id));
        }
        // The strict bound preserves ties with a proof from an earlier group.
        let past_best = if identity {
            at_start
                || best
                    .as_ref()
                    .is_some_and(|(prior, _)| end > prior.start.saturating_add(max_len))
        } else if end >= max_len {
            // Project the earliest possible start of any later hit. Equal
            // starts may still improve the end or canonical rule.
            let lower = view.original(end - max_len..end).start;
            best.as_ref().is_some_and(|(prior, _)| lower > prior.start)
        } else {
            false
        };
        if stop_at_first || past_best {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
}

fn settled_prefix_literal(
    group: &Group,
    text: &str,
    cut: usize,
    best: &mut Option<(Range<usize>, usize)>,
) -> bool {
    let prefix = &text[..text.floor_char_boundary(cut)];
    with_projection(group.search_pipeline(prefix), prefix, |view| {
        visit_first_literal(group, view, best);
        let len = view.text.len();
        let max_len = group.index.max_pattern_len();
        // An unseen hit ends after the cut, so its later end loses a start tie.
        // Its maximum width bounds the earliest possible source start.
        best.as_ref().is_some_and(|(prior, _)| {
            prior.end <= prefix.len()
                && (prior.start == 0
                    || (len >= max_len && view.original(len - max_len..len).start >= prior.start))
        })
    })
}

impl Compiled {
    pub(crate) fn first_literal(&self, text: &str) -> Option<PositionedMatch<'_>> {
        if let Some(rules) = self.plain_rules() {
            return first_plain(&self.groups[0].index, rules, text);
        }
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && group.pipeline == ProcessType::NONE
            && group.single_literal_proof()
        {
            return group
                .index
                .first_literal(text)
                .map(|range| PositionedMatch {
                    result: rules[group.rules[0]].matching(),
                    start: range.start,
                    end: range.end,
                });
        }
        let mut best: Option<(Range<usize>, usize)> = None;
        for group in self.query_groups(text) {
            // A winner at zero can only be improved by a hit ending no later
            // than its source end. Keep equal ranges eligible for rule ties.
            let text = match &best {
                Some((prior, _)) if prior.start == 0 => &text[..prior.end],
                _ => text,
            };
            if group.pipeline != ProcessType::NONE
                && text.len() >= 16 * 1024
                && (!group.single_literal_proof()
                    || best.as_ref().is_some_and(|(prior, _)| prior.end <= 1024))
                && (settled_prefix_literal(group, text, PREFIX_BYTES, &mut best)
                    || ((best.is_some()
                        || group.pipeline.contains(ProcessType::DELETE)
                        || !text.as_bytes()[..1024].is_ascii())
                        && settled_prefix_literal(group, text, 1024, &mut best)))
            {
                continue;
            }
            if group.single_literal_proof() {
                let id = group.rules[0];
                if let Some(range) = positional_literal_range(&group.index, group.pipeline, text)
                    && best.as_ref().is_none_or(|(prior, rule)| {
                        (range.start, range.end, id) < (prior.start, prior.end, *rule)
                    })
                {
                    best = Some((range, id));
                }
                continue;
            }
            with_projection(group.search_pipeline(text), text, |view| {
                visit_first_literal(group, view, &mut best);
            });
        }
        best.map(|(range, id)| PositionedMatch {
            result: rules[id].matching(),
            start: range.start,
            end: range.end,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{ProcessType as Pt, SimpleMatcher};

    #[test]
    fn first_literal_keeps_later_end_with_earlier_start() {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::NONE, 7, "abcdef")
            .add_word(Pt::NONE, 1, "bc")
            .add_word(Pt::NONE, 2, "cdef")
            .add_word(Pt::NONE, 3, "z")
            .build()
            .unwrap();
        let hit = matcher.find_first_match("xxabcdef z").unwrap();
        assert_eq!((hit.result.word_id, hit.start..hit.end), (7, 2..8));
    }

    #[test]
    fn first_literal_preserves_end_and_rule_ties() {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::NONE, 9, "abc")
            .add_word(Pt::NONE, 4, "ab")
            .add_word(Pt::NONE, 2, "ab")
            .add_word(Pt::NORMALIZE, 1, "abc")
            .build()
            .unwrap();
        let hit = matcher.find_first_match("xxabc").unwrap();
        assert_eq!((hit.result.word_id, hit.start..hit.end), (2, 2..4));
    }

    #[test]
    fn first_literal_compares_projected_expansion_ranges() {
        let matcher = SimpleMatcher::builder()
            .add_word(Pt::NORMALIZE, 2, "ffi")
            .add_word(Pt::NORMALIZE, 1, "i")
            .add_word(Pt::NORMALIZE, 3, "f")
            .build()
            .unwrap();
        let hit = matcher.find_first_match("xﬃ").unwrap();
        assert_eq!((hit.result.word_id, hit.start..hit.end), (1, 1..4));
    }

    #[test]
    fn first_plain_matches_raw_reference() {
        for large in [false, true] {
            let mut words = if large {
                ["甲乙丙丁戊己", "乙丙", "丙丁戊己", "天地", "天地人", "中文"]
            } else {
                ["abcdef", "bc", "cdef", "xy", "xyz", "中🙂"]
            }
            .map(str::to_owned)
            .to_vec();
            if large {
                words = ["一", "偁", "悂", "烃"]
                    .map(str::to_owned)
                    .into_iter()
                    .chain(words)
                    .collect();
                words.extend(
                    (0..1_024).map(|i| format!("{}词语", char::from_u32(0x4e00 + i * 5).unwrap())),
                );
            }
            let mut builder = SimpleMatcher::builder();
            for (id, word) in words.iter().enumerate() {
                builder = builder.add_word(Pt::NONE, id as u32, word.as_str());
            }
            let matcher = builder.build().unwrap();
            let long_miss = "🙂无关".repeat(512);
            let texts = [
                String::new(),
                "🙂前abcdef后".into(),
                "一词语偁悂烃".into(),
                long_miss.clone(),
                format!("{long_miss}abcbabcdef"),
                format!("零🙂甲乙丙丁戊己abcdef{long_miss}"),
                format!("🙂天地人xyz{long_miss}"),
                format!("{}abcdef", "x".repeat(4_097)),
            ];
            for text in texts {
                let expected = words
                    .iter()
                    .enumerate()
                    .filter_map(|(id, word)| {
                        text.find(word.as_str())
                            .map(|start| (start, start + word.len(), id as u32))
                    })
                    .min();
                let actual = matcher
                    .find_first_match(&text)
                    .map(|hit| (hit.start, hit.end, hit.result.word_id));
                assert_eq!(actual, expected);
            }
        }
    }
}
