//! Every satisfying rule starts at a verified positive occurrence. A
//! complete search for one remaining condition can settle such a rule.
use super::Scratch;
use crate::{
    Match,
    compiler::{Check, GeneralRules, Group, Owner, SUFFICIENT, Scope, Start, Starts, spelling_bit},
    syntax::{UNCONDITIONAL, boundary},
    views::{Projected, ProjectionBuffer, Transform},
};
use std::ops::ControlFlow;

const PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
// Keep the extra prefix scan small relative to a full fallback.
pub(super) const MIN_INPUT: usize = 8 * PREFIX;

pub(super) struct Watch<'a> {
    dependencies: &'a [u64],
    needed: u64,
    upper: usize,
}

impl Watch<'_> {
    #[inline]
    pub(super) fn observe(&mut self, fact: usize, start: usize, crossed: bool) {
        // A competing rule has at least one positive at or before the
        // bound. That occurrence retains all its other conditions, even
        // if one of them finished first. Keep source ties after expansion.
        if start > self.upper {
            return;
        }
        let row = self.dependencies[fact];
        self.needed |= row;
        // The true earliest start of a counted fact can precede this
        // crossing. The current occurrence still supplies an upper bound.
        if crossed && row & SUFFICIENT != 0 {
            self.upper = start;
        }
    }
}

// Only a complete joined view with end-ordered reports is eligible.
// Once every future start lies after a verified winner, any contender
// must have an accepted positive occurrence in the prefix. For each such
// occurrence we retained every other condition and all further counts.
// A later start cannot improve its own threshold-one anchor or first end.
#[inline(never)]
pub(super) fn watch_first(
    group: &Group,
    view: &Projected<'_>,
    dependencies: &[u64],
    mut record: impl FnMut(usize, std::ops::Range<usize>, Option<&mut Watch<'_>>) -> ControlFlow<usize>,
) {
    let width = group.index.max_pattern_len();
    let mut watch = Some(Watch {
        dependencies,
        needed: 0,
        upper: usize::MAX,
    });
    let mut active = u64::MAX;
    let _ = group.independent_evidence(&view.text, false, |pattern, span| {
        if let Some(prefix) = &watch
            && prefix.upper != usize::MAX
            && span.end > width
            // The lower bound may lie inside an expansion. Keep ties.
            && view.original(span.end - width..span.end).start > prefix.upper
        {
            active = prefix.needed & !SUFFICIENT;
            if active == 0 {
                return ControlFlow::Break(());
            }
            watch = None;
        }
        if active & spelling_bit(pattern) != 0 {
            let result = record(pattern, span, watch.as_mut());
            debug_assert!(result.is_continue());
        }
        ControlFlow::Continue(())
    });
}

#[derive(Clone, Copy)]
struct Candidate<'a> {
    owner: &'a Owner,
    start: usize,
    end: usize,
    raw: bool,
}

impl Candidate<'_> {
    fn key(&self) -> (usize, usize, crate::RuleId) {
        (self.start, self.end, self.owner.id)
    }

    fn resolve(self, plan: &Starts, text: &str, view: Option<&Projected<'_>>) -> Option<Match> {
        let mut end = self.end;
        let check = self.owner.check;
        if !matches!(check, Check::Complete) {
            let projection = view.filter(|_| !self.raw);
            let hay = projection.map_or(text, |view| &*view.text);
            let needle = plan.word(self.owner);
            let from = if matches!(check, Check::Repeat) {
                // Re-open the first occurrence in this exact view. An
                // ignored edit in a borrowed head may change byte offsets
                // when transforming the full document. Overlap is legal.
                memchr::memmem::find(hay.as_bytes(), needle)? + 1
            } else {
                0
            };
            let found = memchr::memmem::find(&hay.as_bytes()[from..], needle);
            if matches!(check, Check::Veto) {
                if found.is_some() {
                    return None;
                }
            } else {
                let at = from + found?;
                let span = at..at + needle.len();
                end = end.max(projection.map_or(span.end, |view| view.original(span).end));
            }
        }
        Some(Match {
            id: self.owner.id,
            start: self.start,
            end,
        })
    }
}

impl Group {
    fn exact_view<'a>(&self, text: &'a str, buffer: &mut ProjectionBuffer) -> Projected<'a> {
        // The folded scanner accepts either ASCII case. A secondary
        // literal lookup needs the exact spelling in the same scope.
        if self.pipeline == Transform::NONE
            || self
                .normalization_check
                .is_some_and(|bits| !crate::views::may_change(text, bits))
        {
            Transform::NONE.projected_with(text, buffer)
        } else if !text.is_ascii()
            && let Some(view) = Projected::aligned(text, None, buffer)
        {
            view
        } else {
            Transform::NORMALIZE.projected_with(text, buffer)
        }
    }
}

impl GeneralRules {
    #[inline(never)]
    pub(super) fn check_starts(&self, text: &str, scratch: &mut Scratch) -> Option<Match> {
        let plan = self.starts.as_deref()?;
        let buffer = &mut scratch.projection;
        let head = &text[..text.floor_char_boundary(PREFIX)];
        let groups = self
            .combined_index()
            .map_or(self.groups.as_slice(), std::slice::from_ref);
        let mut items = [None::<Candidate<'_>>; 4];
        let mut count = 0;
        let mut limit = head.len();
        let mut normalized = None;
        for group in groups {
            if group.requires_non_ascii && head.is_ascii() {
                // Keep the full scanner's ASCII rejection and skip a
                // speculative pass over a head missing a required symbol.
                return None;
            }
            if group.pipeline == Transform::NORMALIZE {
                normalized = Some(group);
            }
            let view = group.exact_view(head, buffer);
            let prefix = &*view.text;
            let Some(cutoff) = prefix.len().checked_sub(group.index.max_pattern_len()) else {
                view.recycle(buffer);
                return None;
            };
            // A hit beyond the prefix can still map to an earlier source
            // boundary inside an expansion. Reject ties at this lower bound.
            limit = limit.min(view.original(cutoff..prefix.len()).start);
            let _ = group.independent_evidence(prefix, false, |pattern, span| {
                let source = view.original(span.clone());
                if source.start >= limit {
                    return ControlFlow::Continue(());
                }
                for target in &*group.targets[pattern] {
                    let action = &plan.actions[target.fact];
                    if matches!(action, Start::Negative) {
                        continue;
                    }
                    let raw = target.scope == Scope::Raw;
                    let (hay, range) = if raw {
                        let word = group
                            .raw_words
                            .get(pattern)
                            .and_then(|w| w.as_deref())
                            .unwrap_or(&prefix[span.clone()]);
                        if &text[source.clone()] != word {
                            continue;
                        }
                        (text, &source)
                    } else {
                        (prefix, &span)
                    };
                    if target.guard != UNCONDITIONAL
                        && target.guard & boundary::class(hay, range) == 0
                    {
                        continue;
                    }
                    // An unknown or evicted owner may still win its
                    // whole start bucket, including ties in expansions.
                    let Start::Unique(owner) = action else {
                        limit = source.start;
                        break;
                    };
                    let candidate = Candidate {
                        owner,
                        start: source.start,
                        end: source.end,
                        raw,
                    };
                    if let Some(previous) = items[..count]
                        .iter_mut()
                        .flatten()
                        .find(|p| p.owner.id == owner.id)
                    {
                        if candidate.key() < previous.key() {
                            *previous = candidate;
                        }
                    } else if count < items.len() {
                        items[count] = Some(candidate);
                        count += 1;
                    } else {
                        let last = items.iter_mut().flatten().max_by_key(|p| p.start).unwrap();
                        if candidate.start < last.start {
                            limit = limit.min(last.start);
                            *last = candidate;
                        } else {
                            limit = candidate.start;
                        }
                    }
                }
                ControlFlow::<()>::Continue(())
            });
            view.recycle(buffer);
        }
        let mut full = None;
        let mut best: Option<Match> = None;
        // A remaining check may only increase the end. Sorting lower
        // bounds lets a verified winner rule out later ties too.
        items[..count].sort_unstable_by_key(|p| p.unwrap().key());
        for c in items[..count].iter().flatten() {
            if c.start >= limit || best.is_some_and(|m| c.key() >= (m.start, m.end, m.id)) {
                break;
            }
            if !c.raw && !matches!(c.owner.check, Check::Complete) && full.is_none() {
                full = Some(normalized?.exact_view(text, buffer));
            }
            if let Some(hit) = c.resolve(plan, text, full.as_ref())
                && best.is_none_or(|m| (hit.end, hit.id) < (m.end, m.id))
            {
                best = Some(hit);
            }
        }
        if let Some(view) = full {
            view.recycle(buffer);
        }
        best
    }
}

#[cfg(test)]
#[path = "../../tests/unit/query/frontier.rs"]
mod tests;
