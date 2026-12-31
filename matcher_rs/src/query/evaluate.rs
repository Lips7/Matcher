//! General rule evaluation for witnesses and IDs.
use super::{Scratch, Seen, stream::Goal};
use crate::{
    RuleId,
    compiler::{Compiled, Group},
    syntax::boundary::BOTH_EDGES,
};
use std::ops::ControlFlow;

pub(super) fn mask_rules(group: &Group, mut proved: u64) -> impl Iterator<Item = usize> + '_ {
    std::iter::from_fn(move || {
        if proved == 0 {
            return None;
        }
        let global = group.rules[proved.trailing_zeros() as usize];
        proved &= proved - 1;
        Some(global.0)
    })
}

#[inline]
fn ready_bits(word: u64) -> u64 {
    // Retain the low bit of a field exactly when it contains 0111.
    word & (word >> 1) & (word >> 2) & !(word >> 3) & 0x1111_1111_1111_1111
}
pub(super) fn block_rules(block: usize, word: u64) -> impl Iterator<Item = usize> {
    ready_rules(block, ready_bits(word))
}

fn first_ready(words: &[u64]) -> Option<usize> {
    words
        .iter()
        .enumerate()
        .find_map(|(block, &word)| block_rules(block, word).next())
}

pub(super) fn dense_witness(words: [u64; 8]) -> ControlFlow<usize> {
    first_ready(&words).map_or(ControlFlow::Continue(()), ControlFlow::Break)
}

// Compute every field before walking set bits so the compiler can vectorize
// the test and discard an entire empty row.
#[inline]
pub(super) fn emit_dense(words: &[u64; 8], mut emit: impl FnMut(usize)) {
    let ready = words.map(ready_bits);
    if ready != [0; 8] {
        for (block, bits) in ready.into_iter().enumerate() {
            for id in ready_rules(block, bits) {
                emit(id);
            }
        }
    }
}
fn ready_rules(block: usize, mut ready: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if ready == 0 {
            return None;
        }
        let id = block * 16 + ready.trailing_zeros() as usize / 4;
        ready &= ready - 1;
        Some(id)
    })
}

impl Compiled {
    // A single self-contained mask needs no shared views, fact lists
    // or reset of the general evaluator.
    #[inline]
    fn mask_indices(
        &self,
        text: &str,
        scratch: &mut Scratch,
        witness: bool,
    ) -> Option<impl Iterator<Item = usize> + '_> {
        let [group] = self.groups.as_slice() else {
            return None;
        };
        let masks = group.view_masks()?;
        let buffer = &mut scratch.projection.text;
        let proved = group
            .normalized_index(text)
            .and_then(|index| {
                // Only unguarded masks have a start filter. Shared lead
                // bits need a longer input to amortize candidate checks.
                let suffix = if text.len() >= crate::search::Impact::MIN_CHECK_BYTES
                    && let Some(starts) = &group.starts
                    && (!starts.clustered || text.len() >= crate::search::MIN_EVIDENCE_BYTES)
                {
                    debug_assert!(group.unguarded);
                    &text[index.skip(&group.index, starts, text)..]
                } else {
                    text
                };
                masks.scan_view(group, suffix, witness, Some(index))
            })
            .unwrap_or_else(|| {
                let view = group.search_pipeline(text).apply_with(text, buffer);
                let proved = masks
                    .scan_view(group, &view, witness, None)
                    .expect("prepared view");
                buffer.recycle(view);
                proved
            });
        Some(mask_rules(group, proved))
    }

    pub(crate) fn any(&self, text: &str, scratch: &mut Scratch) -> Option<RuleId> {
        self.any_rule(text, scratch)
            .map(|i| self.general_rules()[i].id())
    }

    // Boolean callers need only the evidence of a satisfied rule.
    pub(super) fn any_rule(&self, text: &str, scratch: &mut Scratch) -> Option<usize> {
        if let Some(group) = self.direct_majority()
            && group.normalized_index(text).is_none()
        {
            // A direct raw hit survives scalar transforms if the dictionary
            // is stable. Only a complete identity scan may prove absence.
            let hit = if group.stable_terms {
                let end = text.floor_char_boundary(2 * crate::search::MAX_OVERLAP_PATTERN);
                if (group.ascii_folded || end == text.len())
                    && let Some(masks) = group.local_masks()
                {
                    // A folded dictionary can search an ASCII prefix directly.
                    // If edits are likely, prepare the view before scanning
                    // instead of risking a second pass over the whole input.
                    if group.ascii_folded && !text[..end].is_ascii() {
                        return self.mask_indices(text, scratch, true)?.next();
                    }
                    let bits = masks.stable_witness(group, text, &mut scratch.projection.text);
                    return mask_rules(group, bits).next();
                }
                group.index.first_pattern(&text[..end])
            } else if group.search_pipeline(text) == crate::views::Transform::NONE {
                Some(group.index.first_pattern(text)?)
            } else {
                None
            };
            if let Some(id) = hit.and_then(|pattern| group.direct_hit(&self.facts, pattern)) {
                return Some(id.0);
            }
        }
        if let Some(mut ids) = self.mask_indices(text, scratch, true) {
            return ids.next();
        }
        // If every rule has a veto, even a witness needs the complete
        // proof. Read just its populated blocks without touching scratch IDs.
        if let Some((group, table)) = self.counted_index()
            && !group.early_witness
        {
            let words = table.projected(group, text, &mut scratch.projection.text);
            return first_ready(&words[..self.general_rules().len().div_ceil(16)]);
        }
        if let ControlFlow::Break(witness) = self.search(text, scratch, None) {
            return Some(witness);
        }
        scratch.ids.matching_indices(self).next()
    }

    pub(crate) fn all(&self, text: &str, scratch: &mut Scratch, output: &mut Vec<RuleId>) {
        let rules = self.general_rules();
        if let Some(ids) = self.mask_indices(text, scratch, false) {
            output.extend(ids.map(|i| rules[i].id()));
            return;
        }
        if let Some(group) = self.combined_index().or_else(|| self.joint_fold())
            && let Some(proved) = group.tagged_ids(text)
        {
            output.extend(mask_rules(group, proved).map(|id| rules[id].id()));
            return;
        }
        if let Some(masks) = &self.facts.masks {
            if let Some(dense) = &masks.dense
                && let Some(group) = self.combined_index().or_else(|| self.joint_fold())
                && let Some(words) = dense.scan(group, text)
            {
                emit_dense(&words, |id| output.push(rules[id].id()));
                return;
            }
            scratch.ids.begin_masks(masks.initial.len());
            let result = self.joined_proofs(text, scratch, Goal::MaskedIds);
            debug_assert!(matches!(result, ControlFlow::Continue(true)));
            output.extend(
                scratch
                    .ids
                    .masked_indices(&masks.initial)
                    .map(|id| rules[id].id()),
            );
            return;
        }
        if let ControlFlow::Break(hit) = self.raw_threshold(text) {
            if let Some(hit) = hit {
                output.push(hit.id);
            }
            return;
        }
        if let [group] = self.groups.as_slice()
            && let Some(guards) = group.guarded_single_literal()
        {
            let view = group.pipeline.apply(text);
            let classes = group.observed_guard_classes(&view);
            if classes & BOTH_EDGES != 0 {
                output.extend(group.rules.iter().map(|&rule| rules[rule.0].id()));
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
                    .map(|(&rule, _)| rules[rule.0].id()),
            );
            return;
        }
        // The table fully resolves this view. No scratch fact list needs
        // clearing or a second pass to extract matching rules.
        if let Some((group, table)) = self.counted_index() {
            let words = table.projected(group, text, &mut scratch.projection.text);
            for (block, &word) in words[..rules.len().div_ceil(16)].iter().enumerate() {
                for id in block_rules(block, word) {
                    output.push(rules[id].id());
                }
            }
            return;
        }
        let _ = self.search(text, scratch, Some(output));
        output.extend(scratch.ids.matching_indices(self).map(|id| rules[id].id()));
    }

    // A missing output buffer requests one conclusive witness. Masks and
    // anchors resolve their own vetoes and never share rules with other views.
    fn search(
        &self,
        text: &str,
        scratch: &mut Scratch,
        mut output: Option<&mut Vec<RuleId>>,
    ) -> ControlFlow<usize> {
        scratch.ids.clear();
        let witness = output.is_none();
        let goal = if witness { Goal::Witness } else { Goal::Ids };
        if self.joined_proofs(text, scratch, goal)? {
            return ControlFlow::Continue(());
        }
        if let Some(group) = self.raw_expression() {
            let veto = self.deferred_veto(text);
            let result = self.expression_ids(group, text, text, scratch, witness, veto.is_some());
            if result.is_break()
                && let Some(needle) = veto
            {
                if super::contains_veto(text, needle) {
                    scratch.ids.clear();
                    return ControlFlow::Continue(());
                }
                if !witness {
                    return ControlFlow::Continue(());
                }
            }
            return result;
        }
        let rules = self.general_rules();
        let mut shared = (!self.shared_prefixes.is_empty())
            .then(|| crate::views::SharedViews::new(text, self.shared_prefixes));
        let mask = shared.as_ref().map(crate::views::SharedViews::mask);
        let groups = self.remaining_groups(text, mask, witness, |group, covers| {
            let view = group
                .pipeline
                .compact_text(text, &mut scratch.projection.text, covers);
            if !view.is_empty() {
                let result = self.expression_ids(group, text, &view, scratch, false, false);
                debug_assert!(result.is_continue());
            }
            scratch.projection.text.recycle(view);
        });
        for group in Self::active_groups(groups, text, mask) {
            // Direct raw hits settle their rule without a view or evidence.
            if witness && group.pipeline.is_empty() && group.literal_only() {
                if let Some(id) = group.any_literal_rule(text) {
                    return ControlFlow::Break(id);
                }
                continue;
            }
            let pipeline = group.pipeline_for(text, mask);
            let view = match &mut shared {
                Some(shared) => shared.apply(pipeline, &mut scratch.projection.text),
                None => pipeline.apply_with(text, &mut scratch.projection.text),
            };
            if view.is_empty() {
                scratch.projection.text.recycle(view);
                continue;
            }
            if let Some(masks) = group.local_masks() {
                let proved = masks.prove(&group.index, &view, witness);
                scratch.projection.text.recycle(view);
                for global in mask_rules(group, proved) {
                    let Some(output) = &mut output else {
                        return ControlFlow::Break(global);
                    };
                    output.push(rules[global].id());
                }
                // The raw mask has ruled out its whole scope. A packed
                // scan can still answer the remaining transformed rules
                // without materializing a view or nominating candidates.
                if witness
                    && group.pipeline.is_empty()
                    && let Some(joint) = self.combined_index()
                    && let Some(result) = self.packed_witness(joint, text, true)
                {
                    return result;
                }
                continue;
            }
            if let Some(plan) = group.local_anchors() {
                let result =
                    self.search_anchors(&view, scratch, group, plan, output.as_deref_mut());
                scratch.projection.text.recycle(view);
                result?;
                continue;
            }
            let result = if group.literal_only() {
                if let Some(ids) = output.as_deref_mut() {
                    let mut seen = Seen::new(group.literal_count(), &mut scratch.patterns);
                    // Distinct spellings settle their subscribers exactly once
                    // when every rule owns one posting in a single view.
                    if group.local_literal_ids() {
                        group.distinct_literals(&view, &mut seen, |pattern, _| {
                            ids.extend(group.postings(pattern).iter().map(|posting| posting.id));
                            ControlFlow::Continue(())
                        })
                    } else {
                        group.distinct_literals(&view, &mut seen, |pattern, _| {
                            for id in group.pattern_rules(pattern) {
                                scratch
                                    .ids
                                    .notify(self, self.facts.literal(rules, id.0), false)?;
                            }
                            ControlFlow::Continue(())
                        })
                    }
                } else {
                    group
                        .any_literal_rule(&view)
                        .map_or(ControlFlow::Continue(()), ControlFlow::Break)
                }
            } else {
                self.expression_ids(group, text, &view, scratch, witness, false)
            };
            scratch.projection.text.recycle(view);
            result?;
            // A witness can visit the original dictionaries
            // separately. Each rule belongs to exactly one of them, so
            // the completed raw scan has settled even its vetoes.
            if witness && group.pipeline.is_empty() && self.combined_index().is_some() {
                if let Some(id) = scratch.ids.matching_indices(self).next() {
                    return ControlFlow::Break(id);
                }
                scratch.ids.clear();
            }
        }
        ControlFlow::Continue(())
    }

    pub(super) fn presence_ids(
        &self,
        group: &Group,
        view: &str,
        scratch: &mut Scratch,
        witness: bool,
    ) -> ControlFlow<usize> {
        group
            .index
            .group_ids(view, witness, self.presence_hits(group, scratch, witness))
    }

    pub(super) fn presence_hits<'a>(
        &'a self,
        group: &'a Group,
        scratch: &'a mut Scratch,
        witness: bool,
    ) -> impl FnMut(usize) -> ControlFlow<usize> + 'a {
        let ids = &mut scratch.ids;
        let mut seen = Seen::new(group.literal_count(), &mut scratch.patterns);
        move |pattern| {
            if seen.insert(pattern) {
                for entry in &*group.targets[pattern] {
                    ids.notify(self, entry.fact, witness)?;
                }
            }
            ControlFlow::Continue(())
        }
    }

    fn expression_ids(
        &self,
        group: &Group,
        source: &str,
        view: &str,
        scratch: &mut Scratch,
        witness: bool,
        defer_veto: bool,
    ) -> ControlFlow<usize> {
        // If every rule has a veto, a witness cannot settle early.
        // Buffer the evidence and check nominations at the end.
        let witness = witness && group.early_witness;
        // Presence ignores multiplicity. Counts need every occurrence,
        // but only guards inspect its endpoints.
        if group.presence_only() && !defer_veto {
            return self.presence_ids(group, view, scratch, witness);
        }
        let routes = scratch.begin_group(group, source.len());
        if group.unguarded && !defer_veto {
            return group.index.group_ids(view, witness, |pattern| {
                if routes == 0 || !scratch.saturated(group, pattern) {
                    for target in &*group.targets[pattern] {
                        if scratch.count(target.fact, target.threshold) {
                            scratch.ids.notify(self, target.fact, witness)?;
                        }
                    }
                }
                ControlFlow::Continue(())
            });
        }
        let mut remaining = group.distinct_conditions - usize::from(defer_veto);
        group.independent_evidence(view, witness || defer_veto, |pattern, span| {
            if routes != 0 && scratch.saturated(group, pattern) {
                return ControlFlow::Continue(());
            }
            group.dispatch(view, pattern, &span, |target| {
                if defer_veto && target.negative {
                    return ControlFlow::Break(0);
                }
                if scratch.count(target.fact, target.threshold) {
                    scratch.ids.notify(self, target.fact, witness)?;
                    if defer_veto {
                        remaining -= 1;
                        if remaining == 0 {
                            return ControlFlow::Break(0);
                        }
                    }
                }
                ControlFlow::Continue(())
            })
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/query/evaluate.rs"]
mod tests;
