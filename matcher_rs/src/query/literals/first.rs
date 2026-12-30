use std::ops::{ControlFlow, Range};

use super::PREFIX_BYTES;
use crate::query::stream::Goal;
use crate::{
    Match,
    compiler::{Compiled, Group, PlainIndex},
    search::{Hit, Index, MIN_BLOCK_BYTES, NormalizeScan},
    views::{Projected, Transform},
};

const LONG_PREFIX_THRESHOLD: usize = 16 * 1024;

fn with_projection<R>(
    pipeline: Transform,
    text: &str,
    visit: impl FnOnce(&Projected<'_>) -> R,
) -> R {
    if pipeline == Transform::NONE {
        return visit(&pipeline.projected(text));
    }
    crate::query::SCRATCH.with_borrow_mut(|scratch| {
        let view = pipeline.projected_with(text, &mut scratch.projection);
        let result = visit(&view);
        view.recycle(&mut scratch.projection);
        result
    })
}

fn positional_literal_range(group: &Group, text: &str) -> Option<Range<usize>> {
    let index = &group.index;
    let pipeline = group.search_pipeline(text);
    if let Some(token) = group.romanized_token() {
        let raw = index.first_literal(text);
        let prefix = raw.as_ref().map_or(text, |span| &text[..span.start]);
        return token.find(prefix).or(raw);
    }
    if pipeline == Transform::NONE {
        return index.first_literal(text);
    }
    if pipeline == Transform::NORMALIZE {
        return match index.normalize_scan(text) {
            NormalizeScan::Found(range) => Some(range),
            NormalizeScan::Miss => None,
            NormalizeScan::Resume(start) => positional_view_range(index, pipeline, &text[start..])
                .map(|range| start + range.start..start + range.end),
        };
    }
    if pipeline == Transform::DELETE && text.len() > PREFIX_BYTES {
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

fn positional_view_range(index: &Index, pipeline: Transform, text: &str) -> Option<Range<usize>> {
    if pipeline.spaced()
        || text.len() <= PREFIX_BYTES
        || (!pipeline.one_scalar_stage() && text.len() < 8 * 1024)
    {
        // Variant normalization performs better with the projected identity
        // path.
        if pipeline.one_scalar_stage() && pipeline != Transform::VARIANT {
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
    if pipeline == Transform::DELETE && !index.is_delete_literal_possible(text) {
        return None;
    }
    if !prefix.has_identity_offsets() && index.can_chunk_literal(pipeline, text) {
        return index.chunked_literal_range(pipeline, text);
    }
    if pipeline.one_scalar_stage() {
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

#[inline]
fn consider_first(best: &mut Option<(Range<usize>, usize)>, range: Range<usize>, id: usize) {
    if best
        .as_ref()
        .is_none_or(|(prior, rule)| (range.start, range.end, id) < (prior.start, prior.end, *rule))
    {
        *best = Some((range, id));
    }
}

// Share one hot loop between full and prefix scans.
#[inline(never)]
pub(in crate::query) fn visit_first_literal(
    group: &Group,
    view: &Projected<'_>,
    best: &mut Option<(Range<usize>, usize)>,
) {
    // A width-preserving fold can change the bytes without moving any
    // endpoint. The index can then settle start and end ties directly.
    if view.has_identity_offsets() {
        if let Some(hit) = group.earliest_source_literal(&view.text) {
            let id = group.first_subscriber(hit.pattern).0;
            consider_first(best, hit.start..hit.end, id);
        }
        return;
    }
    let max_len = group.index.max_pattern_len();
    let _: ControlFlow<()> = group.index.occurrences(&view.text, |pattern, span| {
        let end = span.end;
        consider_first(best, view.original(span), group.first_subscriber(pattern).0);
        // Project the earliest possible start of any later hit. Equal
        // starts may still improve the end or canonical rule.
        if end >= max_len {
            let lower = view.original(end - max_len..end).start;
            if best.as_ref().is_some_and(|(prior, _)| lower > prior.start) {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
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
        // Appending input can add a trailing separator owned by the last
        // scalar of the prefix. In that case even a source-end tie is possible.
        best.as_ref().is_some_and(|(prior, _)| {
            if group.pipeline.spaced() {
                return len >= max_len && view.original(len - max_len..len).start > prior.start;
            }
            prior.end <= prefix.len()
                && (prior.start == 0
                    || (len >= max_len && view.original(len - max_len..len).start >= prior.start))
        })
    })
}

impl Group {
    #[inline(never)]
    fn first_long_normalized(
        &self,
        index: &crate::search::Normalized,
        text: &str,
    ) -> Option<Option<Hit>> {
        let offset = self
            .starts
            .as_ref()
            .map_or(0, |probe| index.skip(&self.index, probe, text));
        Some(
            index
                .earliest(&self.index, &text[offset..])?
                .map(|mut hit| {
                    hit.start += offset;
                    hit.end += offset;
                    hit
                }),
        )
    }

    fn earliest_source_literal(&self, text: &str) -> Option<Hit> {
        let mapped = self
            .romanized_tokens()
            .and_then(|tokens| tokens.hits(text).next());
        let prefix = mapped
            .as_ref()
            .map_or(text, |(span, _)| &text[..span.start]);
        self.index.earliest_pattern(prefix).or_else(|| {
            let (span, mut mask) = mapped?;
            // All terms in this scalar tie on both endpoints.
            let mut winner = mask.trailing_zeros() as usize;
            while mask & (mask - 1) != 0 {
                mask &= mask - 1;
                let other = mask.trailing_zeros() as usize;
                if self.first_subscriber(other).0 < self.first_subscriber(winner).0 {
                    winner = other;
                }
            }
            Some(Hit::new(span.start, span.end, winner))
        })
    }

    // Keep all earlier starts and ties. In a non-erasing Normalize view,
    // each matched byte can account for at most one four-byte source scalar.
    pub(crate) fn competing_prefix<'t>(&self, text: &'t str, start: usize, end: usize) -> &'t str {
        if start == 0 && !self.pipeline.spaced() {
            &text[..end]
        } else if self.pipeline == Transform::NORMALIZE && crate::views::NORMALIZE_NONEMPTY {
            let limit = start.saturating_add(self.index.max_pattern_len().saturating_mul(4));
            &text[..text.floor_char_boundary(limit)]
        } else {
            text
        }
    }
}

impl Compiled {
    // Each rule belongs to exactly one group, and all subscribers of that
    // group share one proof. No cross-view merge or exhaustive scan is needed.
    pub(crate) fn independent_positions(&self, text: &str, output: &mut Vec<Match>) {
        let rules = self.general_rules();
        for group in &self.groups {
            if let Some(range) = positional_literal_range(group, text) {
                output.extend(group.rules.iter().map(|id| Match {
                    id: rules[id.0].id(),
                    start: range.start,
                    end: range.end,
                }));
            }
        }
    }

    // Source-aligned views can answer the entire leftmost contract.
    // A scalar requiring projection can collapse distinct spans onto
    // the same source range. Resolve those ties over the projected view.
    #[inline]
    fn short_first(&self, text: &str) -> Option<Option<Match>> {
        self.short_answer(text, None, |row| {
            let group = row.group;
            let hit = match row.index {
                Some(index) => match index.earliest(&group.index, text) {
                    Some(hit) => hit,
                    None => return self.projected_first(group, text),
                },
                None => group.index.earliest_pattern(text),
            }?;
            Some(Match {
                id: group.postings(hit.pattern)[0].id,
                start: hit.start,
                end: hit.end,
            })
        })
    }

    fn projected_first(&self, group: &Group, text: &str) -> Option<Match> {
        with_projection(group.pipeline, text, |view| {
            let mut best = None;
            visit_first_literal(group, view, &mut best);
            best.map(|(range, id)| Match {
                id: self.general_rules()[id].id(),
                start: range.start,
                end: range.end,
            })
        })
    }

    pub(crate) fn first_literal(&self, text: &str) -> Option<Match> {
        if let Some(rules) = self.plain_rules() {
            let hit = rules.window_first(text).unwrap_or_else(|base| {
                let text = &text[base..];
                let mut h = match &rules.scan {
                    PlainIndex::Split(s) => s.first(rules.patterns(), text),
                    PlainIndex::Prefix(prefix) => prefix.first(rules.patterns(), text),
                    PlainIndex::Small(filter) => filter.first(rules.patterns(), text),
                    PlainIndex::Search { index, .. } => index.plain_first(text),
                }?;
                h.start += base;
                h.end += base;
                Some(h)
            });
            return hit.map(|hit| Match {
                id: rules.id(hit.pattern),
                start: hit.start,
                end: hit.end,
            });
        }
        if text.len() < MIN_BLOCK_BYTES
            && self.aligned_literal_plan()
            && let Some(answer) = self.short_first(text)
        {
            return answer;
        }
        let rules = self.general_rules();
        if let [group] = self.groups.as_slice()
            && group.pipeline == Transform::NONE
            && group.single_literal_proof()
        {
            return group.index.first_literal(text).map(|range| Match {
                id: rules[group.rules[0].0].id(),
                start: range.start,
                end: range.end,
            });
        }
        let mut best: Option<(Range<usize>, usize)> = None;
        if crate::views::NORMALIZE_NONEMPTY
            && let Some((delete, normalize, d, n)) = self.stream_pair(text)
        {
            let _: ControlFlow<()> =
                Transform::scan_pair::<true, _>(d, n, text, |stage, pattern, prefix, skip, len| {
                    let owner = if stage == Transform::DELETE {
                        delete
                    } else {
                        normalize
                    };
                    let span = stage.source_range_from_end(prefix, skip, len);
                    consider_first(&mut best, span, owner.first_subscriber(pattern).0);
                    ControlFlow::Continue(())
                });
            return best.map(|(range, id)| Match {
                id: rules[id].id(),
                start: range.start,
                end: range.end,
            });
        }
        for group in self.query_groups(text, None, true) {
            let text = best.as_ref().map_or(text, |(prior, _)| {
                group.competing_prefix(text, prior.start, prior.end)
            });
            if group.pipeline != Transform::NONE
                && text.len() >= LONG_PREFIX_THRESHOLD
                && (!group.single_literal_proof()
                    || (group.pipeline.spaced() && group.romanized_token().is_none())
                    || best.as_ref().is_some_and(|(prior, _)| prior.end <= 1024))
                && (settled_prefix_literal(group, text, PREFIX_BYTES, &mut best)
                    || ((best.is_some()
                        || group.pipeline.contains(Transform::DELETE)
                        || (!group.pipeline.spaced() && !text.as_bytes()[..1024].is_ascii()))
                        && settled_prefix_literal(group, text, 1024, &mut best)))
            {
                continue;
            }
            if group.single_literal_proof() {
                let id = group.rules[0].0;
                if let Some(range) = positional_literal_range(group, text) {
                    consider_first(&mut best, range, id);
                }
                continue;
            }
            let mut consider = |pattern, range: Range<usize>| {
                consider_first(&mut best, range, group.first_subscriber(pattern).0);
            };
            if let Some(dfa) = group.stream_dfa(text, Goal::First) {
                let _ = group
                    .pipeline
                    .scan_dfa::<true>(dfa, text, |pattern, prefix, skip, len| {
                        consider(
                            pattern,
                            group.pipeline.source_range_from_end(prefix, skip, len),
                        );
                        ControlFlow::Continue(())
                    });
                continue;
            }
            if let Some(plan) = group.shift(text) {
                crate::views::Shift::scan(
                    [plan],
                    text,
                    true,
                    Transform::source_range_from_end,
                    &mut |_, pattern, range| consider(pattern, range),
                );
                continue;
            }
            if let Some(index) = group.normalized_prefix_index(text)
                && let Some(answer) = if text.len() < MIN_BLOCK_BYTES {
                    index.earliest(&group.index, text)
                } else {
                    group.first_long_normalized(index, text)
                }
            {
                if let Some(hit) = answer {
                    consider(hit.pattern, hit.start..hit.end);
                }
                continue;
            }
            // Prove the earliest match before checking the entire input
            // for normalization keys. A stream index reaching this point
            // already proved ASCII. Longer inputs already tried the prefix.
            if group.pipeline == Transform::NORMALIZE
                && (MIN_BLOCK_BYTES..LONG_PREFIX_THRESHOLD).contains(&text.len())
                && group.stream_index().is_none()
                && !text.is_ascii()
                && settled_prefix_literal(group, text, PREFIX_BYTES, &mut best)
            {
                continue;
            }
            if group.ascii_folded {
                crate::query::SCRATCH.with_borrow_mut(|scratch| {
                    let view = Projected::folded(text, &mut scratch.projection);
                    visit_first_literal(group, &view, &mut best);
                    view.recycle(&mut scratch.projection);
                });
            } else {
                with_projection(group.search_pipeline(text), text, |view| {
                    visit_first_literal(group, view, &mut best);
                });
            }
        }
        best.map(|(range, id)| Match {
            id: rules[id].id(),
            start: range.start,
            end: range.end,
        })
    }
}
