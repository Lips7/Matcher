mod first;
mod plain;
mod witness;

use std::ops::{ControlFlow, Range};

pub(super) use first::visit_first_literal;

use super::{
    LiteralBits, Seen,
    stream::{Goal, Stream},
};
use crate::{
    Match, RuleId,
    compiler::{Compiled, FoldedLiterals, Group, LiteralSubscriber},
    views::{Projected, Transform},
};

const PREFIX_BYTES: usize = 64;

// Keep the first word of each proof set local. Higher ordinals still
// use the sparse set, including in reduced views with global rule IDs.
#[inline]
fn short_set(len: usize, bitmap: &mut super::Bitmap) -> impl FnMut(usize) -> bool + '_ {
    let mut low = 0_u64;
    let mut other = Seen::new(len, bitmap);
    move |id| {
        if id >= u64::BITS as usize {
            return other.insert(id);
        }
        let bit = 1_u64 << id;
        let fresh = low & bit == 0;
        low |= bit;
        fresh
    }
}

impl Transform {
    // Literal queries run outside the general evaluator's scratch borrow.
    pub(crate) fn with_literal_view<R>(self, text: &str, visit: impl FnOnce(&str) -> R) -> R {
        if self == Self::NONE {
            return visit(text);
        }
        super::SCRATCH.with_borrow_mut(|scratch| {
            let buffer = &mut scratch.projection.text;
            let view = self.apply_with(text, buffer);
            let result = visit(&view);
            buffer.recycle(view);
            result
        })
    }
}

impl FoldedLiterals {
    // An exact raw occurrence contributes its whole normalized key. The
    // source check rejects aliases and partial expansions. Do not suppress
    // repeated DFA states or suffixes until each raw posting has matched.
    #[inline(never)]
    pub(crate) fn collect(&self, text: &str, emit: &mut dyn FnMut(Match)) {
        super::SCRATCH.with_borrow_mut(|scratch| {
            let seen = &mut scratch.patterns;
            seen.begin(0);
            let mut remaining = self.postings.len();
            let mut deliver = |pattern, span: Range<usize>, view: Option<&Projected<'_>>| {
                if seen.contains(pattern) {
                    return ControlFlow::Continue(());
                }
                let range = match view {
                    Some(v) => v.original(span),
                    None => span,
                };
                let posting = &self.postings[pattern];
                if let Some(word) = &posting.raw
                    && text[range.clone()] != **word
                {
                    return ControlFlow::Continue(());
                }
                seen.mark_growing(pattern);
                emit(Match {
                    id: posting.id,
                    start: range.start,
                    end: range.end,
                });
                remaining -= 1;
                if remaining == 0 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            };
            // Prefix labels preserve source offsets. If an edit requires
            // projection, keep postings already delivered on the prefix.
            if let Some(index) = &self.normalized
                && crate::search::Normalized::preferred(text)
                && !matches!(
                    index.scan(&self.index, text, |id, span| deliver(id, span, None)),
                    ControlFlow::Continue(Some(_))
                )
            {
                return;
            }
            let view = if self.ascii_folded {
                Projected::folded(text, &mut scratch.projection)
            } else if text.len() >= 128
                && !text.is_ascii()
                && let Some(view) = Projected::aligned(text, None, &mut scratch.projection)
            {
                view
            } else {
                Transform::NORMALIZE.projected_with(text, &mut scratch.projection)
            };
            let _ = self
                .index
                .group_hits(&view.text, |id, span| deliver(id, span, Some(&view)));
            view.recycle(&mut scratch.projection);
        });
    }
}

// A view binds the selected dictionary to the scanner that can
// interpret its pattern keys on this row.
#[derive(Clone, Copy)]
struct ShortView<'a> {
    group: &'a Group,
    index: Option<&'a crate::search::Normalized>,
    text: &'a str,
}

impl Compiled {
    #[inline]
    pub(super) fn try_short_ids(&self, text: &str, out: &mut Vec<RuleId>) -> bool {
        if text.len() >= crate::search::MIN_EVIDENCE_BYTES || !self.aligned_literal_plan() {
            return false;
        }
        if !self.aligned_alternatives() {
            return self.short_direct(text, false, &mut |hit| out.push(hit.id));
        }
        self.short_alternative_ids(text, out)
    }

    #[inline(never)]
    fn short_alternative_ids(&self, text: &str, out: &mut Vec<RuleId>) -> bool {
        self.with_short_view(text, |row| {
            let group = row.group;
            if let Some(masks) = group.literal_masks() {
                let proved = self.short_mask(row, masks, false, |_, _, _| {});
                let rules = self.general_rules();
                out.extend(super::evaluate::mask_rules(group, proved).map(|i| rules[i].id()));
                return;
            }
            if let Some(postings) = group.single_subscribers() {
                return self.short_single_subscribers(row, postings, false, |hit| out.push(hit.id));
            }
            super::LITERAL_BITS.with_borrow_mut(|bits| {
                let [patterns, ids, ..] = &mut bits.rules;
                // A reduced ASCII view has fewer possible witnesses but
                // its rule ordinals still index the entire dictionary.
                let mut fresh = short_set(self.rule_count(), ids);
                let start = out.len();
                self.short_postings(row, false, patterns, |i, hit, count| {
                    if fresh(i) {
                        out.push(hit.id);
                        if out.len() - start == count {
                            return ControlFlow::Break(());
                        }
                    }
                    ControlFlow::Continue(())
                })
            })
        })
    }

    #[inline]
    pub(super) fn try_short_positions(&self, text: &str, out: &mut Vec<Match>) -> bool {
        if text.len() >= crate::search::MIN_EVIDENCE_BYTES || !self.aligned_literal_plan() {
            return false;
        }
        if !self.aligned_alternatives() {
            return self.short_direct(text, true, &mut |hit| out.push(hit));
        }
        self.short_alternative_positions(text, out)
    }

    #[inline(never)]
    fn short_alternative_positions(&self, text: &str, out: &mut Vec<Match>) -> bool {
        self.with_short_view(text, |row| {
            let group = row.group;
            if self.first_alternative_positions()
                && let Some(masks) = group.literal_masks()
            {
                let rules = self.general_rules();
                self.short_mask(row, masks, true, |new, span, view| {
                    if new == 0 {
                        return;
                    }
                    // Project only if this spelling proves at least one new rule.
                    let span = match view {
                        Some(view) => view.original(span),
                        None => span,
                    };
                    for id in super::evaluate::mask_rules(group, new) {
                        out.push(Match {
                            id: rules[id].id(),
                            start: span.start,
                            end: span.end,
                        });
                    }
                });
                return;
            }
            if self.first_alternative_positions()
                && let Some(postings) = group.single_subscribers()
            {
                return self.short_single_subscribers(row, postings, true, |hit| out.push(hit));
            }
            super::LITERAL_BITS.with_borrow_mut(|bits| {
                let offsets = &mut bits.rows;
                let start = out.len();
                self.short_postings(row, true, &mut bits.rules[0], |i, hit, count| {
                    if i >= offsets.len() {
                        offsets.resize(i + 1, 0);
                    }
                    // Validate stale offsets against this row and public ID.
                    // Even after all IDs are known a later alternative can
                    // improve the source interval, including across a retry.
                    if let Some(old) = out[start..].get_mut(offsets[i] as usize)
                        && old.id == hit.id
                    {
                        if (hit.start, hit.end) < (old.start, old.end) {
                            *old = hit;
                        }
                    } else {
                        offsets[i] = (out.len() - start) as u32;
                        out.push(hit);
                        if out.len() - start == count && self.first_alternative_positions() {
                            return ControlFlow::Break(());
                        }
                    }
                    ControlFlow::Continue(())
                })
            })
        })
    }

    // When each spelling names exactly one rule, the rule set alone
    // suppresses repeat work, including on a normalized retry.
    #[inline(always)]
    fn short_single_subscribers(
        &self,
        row: ShortView<'_>,
        postings: &[LiteralSubscriber],
        positions: bool,
        mut emit: impl FnMut(Match),
    ) {
        super::LITERAL_BITS.with_borrow_mut(|bits| {
            let mut fresh = short_set(self.rule_count(), &mut bits.rules[0]);
            let mut left = row.group.rules.len();
            self.short_scan(row, positions, |pattern, span, view| {
                let posting = postings[pattern];
                if fresh(posting.rule().0) {
                    let span = match view {
                        Some(view) => view.original(span),
                        None => span,
                    };
                    emit(Match {
                        id: posting.id,
                        start: span.start,
                        end: span.end,
                    });
                    left -= 1;
                    if left == 0 {
                        return ControlFlow::Break(());
                    }
                }
                ControlFlow::Continue(())
            })
        })
    }

    // Both single-posting contracts share one visitor. Alternatives
    // can also use the local subscription masks.
    #[inline(never)]
    fn short_direct(&self, text: &str, positions: bool, emit: &mut dyn FnMut(Match)) -> bool {
        self.with_short_view(text, |row| {
            super::LITERAL_BITS.with_borrow_mut(|bits| {
                self.short_postings(row, positions, &mut bits.rules[0], |_, hit, _| {
                    emit(hit);
                    ControlFlow::Continue(())
                })
            })
        })
    }

    #[inline(always)]
    fn with_short_view(&self, text: &str, visit: impl FnOnce(ShortView<'_>)) -> bool {
        self.short_answer(text, (), visit).is_some()
    }

    // Some includes a definitive miss. None delegates to the general
    // query when the source cannot provide the requested proof.
    #[inline(always)]
    fn short_answer<T>(
        &self,
        text: &str,
        miss: T,
        visit: impl FnOnce(ShortView<'_>) -> T,
    ) -> Option<T> {
        let original = &self.groups[0];
        let (group, index) = if original.pipeline == Transform::NONE {
            (original, None)
        } else if text.is_ascii() {
            let Some(group) = self.ascii_literal_view() else {
                return Some(miss);
            };
            if !group.ascii_folded && !group.ascii_subset() {
                return None;
            }
            (group, None)
        } else {
            (original, Some(original.normalized.as_deref()?))
        };
        Some(visit(ShortView { group, index, text }))
    }

    // IDs only need the final union. Positions consume newly proved
    // rules at the first hit, after the compiler has ruled out improvements.
    #[inline(always)]
    fn short_mask(
        &self,
        row: ShortView<'_>,
        (masks, full): (&[u64], u64),
        positions: bool,
        mut notify: impl FnMut(u64, Range<usize>, Option<&Projected<'_>>),
    ) -> u64 {
        let mut proved = 0_u64;
        self.short_scan(row, positions, |pattern, span, view| {
            let mask = masks[pattern];
            notify(mask & !proved, span, view);
            proved |= mask;
            if proved == full {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        proved
    }

    #[inline(always)]
    fn short_postings(
        &self,
        row: ShortView<'_>,
        positions: bool,
        patterns: &mut super::Bitmap,
        mut emit: impl FnMut(usize, Match, usize) -> ControlFlow<()>,
    ) {
        let group = row.group;
        let mut remaining = group.literal_count();
        let mut fresh = short_set(remaining, patterns);
        let deliver = |pattern, span: Range<usize>, view: Option<&Projected<'_>>| {
            if fresh(pattern) {
                let span = match view {
                    Some(view) => view.original(span),
                    None => span,
                };
                for posting in group.postings(pattern) {
                    emit(
                        posting.rule().0,
                        Match {
                            id: posting.id,
                            start: span.start,
                            end: span.end,
                        },
                        group.rules.len(),
                    )?;
                }
                remaining -= 1;
                if remaining == 0 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        };
        self.short_scan(row, positions, deliver)
    }

    #[inline(always)]
    fn short_scan(
        &self,
        row: ShortView<'_>,
        positions: bool,
        mut deliver: impl FnMut(usize, Range<usize>, Option<&Projected<'_>>) -> ControlFlow<()>,
    ) {
        let ShortView { group, index, text } = row;
        let mut hit = |pattern, span| deliver(pattern, span, None);
        let Some(index) = index else {
            // Reserve early delivery for at least two distinct spellings
            // per rule on average. A lone alternative rarely saves a block.
            let early = group.rules.len() <= group.literal_count() / 2
                && (!positions || self.first_alternative_positions());
            let _ = group.index.evidence(text, early, hit);
            return;
        };
        // Keep the same collector across source and normalized scans.
        // Only IDs can accept exact hits before ruling out relevant edits.
        let goal = if positions {
            Goal::Positions
        } else {
            Goal::Ids
        };
        if let Some((prefix, deferred)) = group.source_scan(text, goal)
            && (prefix.visit(text, &mut hit).is_break()
                || deferred.is_none_or(|impact| impact.clear(text)))
        {
            return;
        }
        if group.scan_aligned(index, text, &mut hit) {
            return;
        }
        // Retry in the same spelling set. A crossing match can add
        // a spelling but cannot precede its own earlier occurrence.
        if positions {
            super::SCRATCH.with_borrow_mut(|scratch| {
                let view = group.pipeline.projected_with(text, &mut scratch.projection);
                let _ = group.index.group_hits(&view.text, |pattern, span| {
                    deliver(pattern, span, Some(&view))
                });
                view.recycle(&mut scratch.projection);
            });
        } else {
            group.pipeline.with_literal_view(text, |view| {
                let _ = group.index.group_hits(view, hit);
            });
        }
    }

    pub(crate) fn all_literals(
        &self,
        text: &str,
        bits: &mut LiteralBits,
        output: &mut Vec<RuleId>,
    ) {
        if let Some(rules) = self.plain_rules() {
            return rules.all_ids(text, bits, output);
        }
        if let Some(plan) = self.folded_literals(text) {
            return plan.collect(text, &mut |hit| output.push(hit.id));
        }
        if let [group] = self.groups.as_slice()
            && group.single_literal_proof()
        {
            let found = group.literal_exists(text);
            if found {
                output.extend(group.postings(0).iter().map(|posting| posting.id));
            }
            return;
        }
        let rule_count = self.rule_count();
        let mut seen = Seen::new(rule_count, &mut bits.rules[0]);
        let mut delivered = 0usize;
        let mut groups = self.query_groups(text, None, false).peekable();
        while let Some(group) = groups.next() {
            let stream = group.exhaustive_stream(text, Goal::Ids, &mut groups);
            let (extra_rules, extra_patterns) = match stream {
                Stream::Pair(next, ..) => (next.rules.len(), next.literal_count()),
                _ => (0, 0),
            };
            // Another view may already have proved some of these rules.
            let limit = delivered
                .saturating_add(group.rules.len())
                .saturating_add(extra_rules)
                .min(rule_count);
            let mut emit = |posting: &LiteralSubscriber| {
                if seen.insert(posting.rule().0) {
                    delivered += 1;
                    output.push(posting.id);
                }
                delivered
            };
            if group.single_literal_proof() {
                if group.literal_exists(text) {
                    for posting in group.postings(0) {
                        emit(posting);
                    }
                }
            } else if !group.scan_shifts(
                text,
                &mut groups,
                Goal::Ids,
                |_, _, _, _| (),
                |owner, pattern, ()| {
                    for posting in owner.postings(pattern) {
                        emit(posting);
                    }
                },
            ) {
                // A spelling belongs to one view. Reuse its index directly
                // across retries, reserving disjoint keys for a paired scan.
                let base = group.literal_count();
                let mut patterns = Seen::new(base + extra_patterns, &mut bits.facts);
                let mut visit = |owner: &Group, pattern: usize, offset: usize| {
                    let postings = owner.postings(pattern);
                    if postings.len() == 1 || patterns.insert(offset + pattern) {
                        for posting in postings {
                            if emit(posting) == limit {
                                return ControlFlow::Break(());
                            }
                        }
                    }
                    ControlFlow::Continue(())
                };
                match stream {
                    Stream::Pair(next, delete, normalize) => {
                        let _ = Transform::scan_pair::<false, _>(
                            delete,
                            normalize,
                            text,
                            |stage, pattern, _, _, _| {
                                if stage == Transform::DELETE {
                                    visit(group, pattern, 0)
                                } else {
                                    visit(next, pattern, base)
                                }
                            },
                        );
                    }
                    Stream::Single(dfa) => {
                        let _ = Transform::scan_normalize_ids(dfa, text, |pattern| {
                            visit(group, pattern, 0)
                        });
                    }
                    Stream::Source(..) | Stream::Separate => {
                        let mut one = |pattern| visit(group, pattern, 0);
                        let complete = if let Stream::Source(prefix, deferred) = stream {
                            prefix.visit(text, &mut |id, _| one(id)).is_break()
                                || deferred.is_none_or(|impact| impact.clear(text))
                        } else {
                            false
                        };
                        // The same visitor deduplicates stable source hits on retry.
                        if !complete {
                            group.scan_literal_ids(text, one);
                        }
                    }
                }
            }
            if delivered == rule_count {
                return;
            }
        }
    }
}

impl Group {
    // Retain the byte filter or parallel lanes for a compact alphabet
    // when normalization cannot introduce or remove a match.
    // A scalar projection barrier asks the caller to retry with a view.
    pub(in crate::query) fn scan_aligned(
        &self,
        index: &crate::search::Normalized,
        text: &str,
        visit: impl FnMut(usize, Range<usize>) -> ControlFlow<()>,
    ) -> bool {
        if text.len() >= crate::search::MIN_EVIDENCE_BYTES
            && self.prefer_byte_scan
            && self.search_pipeline(text) == Transform::NONE
        {
            let _ = self.index.group_hits(text, visit);
            return true;
        }
        !matches!(
            index.scan(&self.index, text, visit),
            ControlFlow::Continue(Some(_))
        )
    }

    fn scan_literal_ids(&self, text: &str, mut visit: impl FnMut(usize) -> ControlFlow<()>) {
        // The caller deduplicates rule IDs across views and retries.
        let text = if let Some((index, start)) = self.normalized_literal_scan(text) {
            let suffix = &text[start..];
            if self.scan_aligned(index, suffix, |id, _| visit(id)) {
                return;
            }
            suffix
        } else {
            text
        };
        let mut scan = |input: &str| {
            let mut search = |view: &str| self.scan_patterns(view, |pattern, _| visit(pattern));
            if !self.ascii_folded {
                return self.search_pipeline(input).with_literal_view(input, search);
            }
            let Some((prefix, suffix)) = crate::views::folded_parts(input) else {
                return search(input);
            };
            super::SCRATCH.with_borrow_mut(|scratch| {
                let buffer = &mut scratch.projection.text;
                let view = buffer.folded(prefix, suffix);
                let result = search(&view);
                buffer.recycle(std::borrow::Cow::Owned(view));
                result
            })
        };
        // Only a complete set of proofs can stop at the cut: a match may span it.
        if self.pipeline != Transform::NONE
            && text.len() >= 4096
            && self.rules.len() <= 64
            && scan(&text[..text.floor_char_boundary(PREFIX_BYTES)]).is_break()
        {
            return;
        }
        let _ = scan(text);
    }

    pub(super) fn distinct_literals<B>(
        &self,
        text: &str,
        seen: &mut Seen<'_>,
        mut record: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.scan_patterns(text, |pattern, span| {
            if seen.insert(pattern) {
                record(pattern, span)
            } else {
                ControlFlow::Continue(())
            }
        })
    }

    // Enumerate exact hits without applying guards. The compiler must
    // prove that all subscribers have one unconditional positive segment.
    #[inline]
    fn scan_patterns<B>(
        &self,
        text: &str,
        mut visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if let Some(tokens) = self.romanized_tokens() {
            // A mapped scalar separates ASCII runs. Merge in source order
            // so the first proof of a shared posting remains authoritative.
            let mut from = 0;
            for (span, mut mask) in tokens.hits(text) {
                if span.start > from {
                    self.index.group_hits(&text[from..span.start], |id, r| {
                        visit(id, from + r.start..from + r.end)
                    })?;
                }
                from = span.end;
                while mask != 0 {
                    visit(mask.trailing_zeros() as usize, span.clone())?;
                    mask &= mask - 1;
                }
            }
            self.index.group_hits(&text[from..], |id, r| {
                visit(id, from + r.start..from + r.end)
            })
        } else {
            self.index.group_hits(text, visit)
        }
    }
}
