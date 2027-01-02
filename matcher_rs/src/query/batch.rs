use crate::{
    Match, RuleId,
    compiler::{Compiled, GeneralRules, Group},
    query::{LITERAL_BITS, Seen},
    search::{BatchAction, BatchDfa, MIN_BLOCK_BYTES, MIN_EVIDENCE_BYTES, RowEvidence},
};

fn map<'a, T>(texts: &[&'a str], output: &mut [T], mut f: impl FnMut(&'a str) -> T) {
    for (slot, &text) in output.iter_mut().zip(texts) {
        *slot = f(text);
    }
}

struct ProofRows<'a, const POS: bool> {
    group: &'a Group,
    batch: BatchDfa<'a>,
    use_shared: bool,
}

impl GeneralRules {
    // General queries share one scratch borrow per batch.
    fn batch_witness<T: Default + PartialEq>(
        &self,
        texts: &[&str],
        output: &mut [T],
        literal: impl Fn(&str) -> T,
        answer: impl Fn(Option<usize>) -> T,
        aligned: impl Fn(&Group, &BatchDfa<'_>, &[&str], &mut [T]),
    ) {
        if self.literal_queries() {
            if let Some((group, batch)) = self.aligned_literals(texts) {
                return aligned_tiles::<true, _>(
                    group,
                    texts,
                    output,
                    |text, slot| *slot = literal(text),
                    |active, slots, retry| {
                        aligned(group, &batch, active, slots);
                        // A source witness survives folding. Only missing rows
                        // can need another pass from the first edit.
                        if let Some(dfa) = retry {
                            for (&text, slot) in active.iter().zip(slots) {
                                if !text.is_empty()
                                    && *slot == T::default()
                                    && let Some(pattern) = group.folded_miss(dfa, text)
                                {
                                    *slot = answer(Some(group.first_subscriber(pattern).0));
                                }
                            }
                        }
                    },
                );
            }
            return map(texts, output, literal);
        }
        super::SCRATCH.with_borrow_mut(|scratch| {
            let mut single = |text: &str| {
                if text.is_empty() {
                    return T::default();
                }
                answer(self.any_rule(text, scratch))
            };
            // A combined index can settle both scopes in one scan. Keep
            // the ordinary early exit if any rule can win before row end.
            if let Some(group) = self.combined_index()
                && !group.early_witness
                && let Some(batch) = proof_batch(group, texts)
                && mask_rows(
                    group,
                    &batch,
                    texts,
                    output,
                    |text, slot| *slot = single(text),
                    |slot, mask| *slot = answer(super::evaluate::mask_rules(group, mask).next()),
                )
            {
                return;
            }
            map(texts, output, single);
        });
    }
}

const MIN_BATCH: usize = 8;
const TILE: usize = 64;

fn eligible<'a, const SHORT_ROWS: usize>(
    texts: &[&str],
    compiled: &'a Compiled,
) -> Option<(&'a crate::compiler::PackedRules, BatchDfa<'a>, bool)> {
    if texts.len() < MIN_BATCH {
        return None;
    }
    let Compiled::Packed(rules) = compiled else {
        return None;
    };
    // Only exhaustive queries pay for the longer selectivity probe.
    let batch = if SHORT_ROWS == 1 {
        rules.exhaustive_batch_dfa(texts)?
    } else {
        rules.batch_dfa()?
    };
    // Position queries need a full group. Exhaustive scans can collect individual rows.
    if SHORT_ROWS > 0 {
        texts
            .iter()
            .filter(|text| (1..MIN_BLOCK_BYTES).contains(&text.len()))
            .nth(SHORT_ROWS - 1)?;
    } else if matches!(rules.scan, crate::compiler::PlainIndex::Split(_))
        && texts.iter().all(|text| text.len() >= MIN_BLOCK_BYTES)
    {
        return None;
    }
    let vector = rules.vectorized() && batch.vector_rows(texts);
    if vector && rules.prefer_rows(texts, (SHORT_ROWS == 0).then_some(&batch)) {
        return None;
    }
    Some((rules, batch, vector))
}

// Preserve row numbers for ragged batches. Finish projected rows before
// the DFA borrows any scratch space that the fallback can also use.
fn aligned_tiles<'t, const WITNESS: bool, T>(
    group: &Group,
    texts: &[&'t str],
    output: &mut [T],
    mut fallback: impl FnMut(&'t str, &mut T),
    scan: impl Fn(&[&'t str], &mut [T], Option<&crate::search::Dfa>),
) {
    let retry = if WITNESS && group.ascii_folded {
        group.stream_index()
    } else {
        None
    };
    let limit = group.index.proof_row_limit();
    for (rows, slots) in texts.chunks(TILE).zip(output.chunks_mut(TILE)) {
        let needs_row = |text: &str| {
            text.len() >= limit
                || (group.ascii_subset() && !text.is_ascii())
                || (group.ascii_folded
                    && retry.is_none()
                    && !crate::views::only_ascii_case_changes(text))
        };
        // Forward a whole tile when all rows already have source offsets.
        let Some(first) = rows.iter().position(|text| needs_row(text)) else {
            scan(rows, slots, retry);
            continue;
        };
        let mut active = [""; TILE];
        let mut end = first;
        active[..first].copy_from_slice(&rows[..first]);
        fallback(rows[first], &mut slots[first]);
        for i in first + 1..rows.len() {
            if needs_row(rows[i]) {
                fallback(rows[i], &mut slots[i]);
            } else {
                active[i] = rows[i];
                end = i + 1;
            }
        }
        // An entire tile may need the original Unicode dictionary.
        if end != 0 {
            scan(&active[..end], &mut slots[..end], retry);
        }
    }
}

fn proof_batch<'a>(group: &'a Group, texts: &[&str]) -> Option<BatchDfa<'a>> {
    if texts.len() < MIN_BATCH {
        return None;
    }
    if (!group.ascii_folded && group.pipeline != crate::Transform::NONE)
        || group.quads.is_some()
        // A folded hit can fail a raw spelling check. It cannot
        // retire all subscribers of the folded key at once.
        || (group.ascii_folded && !group.route_limits.is_empty())
    {
        return None;
    }
    let batch = group.index.batch_dfa()?;
    let limit = group.index.proof_row_limit();
    texts
        .iter()
        .filter(|text| (1..limit).contains(&text.len()))
        .nth(MIN_BATCH - 1)?;
    Some(batch)
}

fn mask_rows<'t, T>(
    group: &Group,
    batch: &BatchDfa<'_>,
    texts: &[&'t str],
    output: &mut [T],
    fallback: impl FnMut(&'t str, &mut T),
    emit: impl Fn(&mut T, u64),
) -> bool {
    let Some(scan) = group.aligned_masks() else {
        return false;
    };
    aligned_tiles::<false, _>(group, texts, output, fallback, |active, slots, _| {
        // Each row keeps its proof across lane refills and suffixes.
        let mut proofs = [scan.begin(); TILE];
        scan.visit(batch, active, &mut proofs);
        for ((proof, slot), text) in proofs.iter().zip(slots).zip(active) {
            // Empty placeholders have already gone through fallback.
            if !text.is_empty() {
                emit(slot, proof.proved());
            }
        }
    });
    true
}

impl GeneralRules {
    fn aligned_literals(&self, texts: &[&str]) -> Option<(&Group, BatchDfa<'_>)> {
        if texts.len() < MIN_BATCH || !self.literal_queries() {
            return None;
        }
        let [group] = self.groups.as_slice() else {
            return None;
        };
        // The original group remains available for every non-ASCII row.
        let group = self.ascii_literals().unwrap_or(group);
        if group.pipeline != crate::Transform::NONE
            && !(group.pipeline == crate::Transform::NORMALIZE && group.ascii_folded)
        {
            return None;
        }
        let batch = group.index.batch_dfa()?;
        texts
            .iter()
            .filter(|text| (1..MIN_EVIDENCE_BYTES).contains(&text.len()))
            .nth(MIN_BATCH - 1)?;
        Some((group, batch))
    }

    // With one literal view the DFA can settle the earliest source span.
    // Multiple subscribers of the same pattern tie on both endpoints.
    fn aligned_literal_first(&self, texts: &[&str]) -> Option<Vec<Option<Match>>> {
        let (group, batch) = self.aligned_literals(texts)?;
        let mut output = vec![None; texts.len()];
        aligned_tiles::<false, _>(
            group,
            texts,
            &mut output,
            |text, slot| *slot = self.find(text),
            |active, slots, _| {
                batch.earliest(active, |i, hit| {
                    slots[i] = Some(Match {
                        id: group.postings(hit.pattern)[0].id,
                        start: hit.start,
                        end: hit.end,
                    });
                });
            },
        );
        Some(output)
    }

    // Only one self-contained expression dictionary can settle every rule.
    // Preserve the early exit when a direct hit can settle the first proof.
    fn proof_rows<const POS: bool>(&self, texts: &[&str]) -> Option<ProofRows<'_, POS>> {
        if self.literal_queries() || self.direct_majority().is_some() {
            return None;
        }
        let (group, standalone) = if let Some(proof) = self.folded_proof() {
            (proof.group, false)
        } else {
            let [group] = self.groups.as_slice() else {
                return None;
            };
            if group.literal_only() || group.local_anchors().is_some() {
                return None;
            }
            (group, true)
        };
        // The shared ID collector cannot verify counts or guards.
        let limited = !group.route_limits.is_empty();
        if !POS && limited && !group.presence_only() {
            return None;
        }
        Some(ProofRows {
            group,
            batch: proof_batch(group, texts)?,
            // Only a standalone presence proof can retire a spelling
            // without a limit. Folded hits may leave raw subscribers pending.
            use_shared: limited || (!POS && standalone && group.presence_only()),
        })
    }

    // Interleave independent rows only when DFA end offsets are source
    // offsets. ASCII case changes also preserve both word boundaries.
    // Finish one document at a time so counters and vetoes stay local.
    #[inline(never)]
    fn batch_proofs<'a, const POS: bool, T>(
        &self,
        texts: &[&'a str],
        plan: ProofRows<'_, POS>,
        output: &mut [T],
        fallback: impl Fn(&'a str, &mut T),
        mut emit: impl FnMut(&mut T, RuleId, usize, usize),
    ) {
        let ProofRows {
            group,
            batch,
            use_shared,
        } = plan;
        let dense = self
            .facts
            .masks
            .as_ref()
            .and_then(|m| m.dense.as_deref())
            .filter(|_| !POS);
        let single = self.counted_index().filter(|_| !POS);
        let limit = group.index.proof_row_limit();
        let eligible = |text: &str| {
            text.len() < limit
                && !(group.requires_non_ascii && text.is_ascii())
                && (!group.ascii_folded || crate::views::only_ascii_case_changes(text))
        };
        batch.evidence(texts, eligible, |i, row| {
            let text = texts[i];
            let slot = &mut output[i];
            let Some(row) = row else {
                return fallback(text, slot);
            };
            // The shared scan already skips rows without evidence. Accumulate
            // one proof at a time outside the transition loop.
            let mut emit_proof = |proof| {
                let rules = &self.rules;
                super::evaluate::emit_dense(&proof, |id| emit(slot, rules[id].id(), 0, 0));
            };
            if let Some((_, table)) = single {
                return emit_proof(table.projected_row(text, row));
            }
            if let Some(dense) = dense {
                return emit_proof(dense.row(group, text, row));
            }
            super::SCRATCH.with_borrow_mut(|scratch| {
                if POS {
                    scratch.ranges.clear();
                } else {
                    scratch.ids.clear();
                }
                if use_shared {
                    self.shared_proofs::<POS>(group, text, row, scratch);
                } else {
                    let goal = if POS {
                        scratch.positions.clear();
                        super::Goal::Positions
                    } else {
                        scratch.begin_terms();
                        super::Goal::Ids
                    };
                    let _ = row.visit(self.aligned_hits::<POS>(group, text, scratch, goal));
                }
                if POS {
                    scratch.finish_positions();
                    self.emit_positions(scratch, |h| emit(slot, h.id, h.start, h.end));
                } else {
                    let rules = &self.rules;
                    for j in scratch.ids.matching_indices(self) {
                        emit(slot, rules[j].id(), 0, 0);
                    }
                }
            });
        });
    }

    // Reuse single-view consumers, including the raw positional horizon.
    #[inline(never)]
    fn shared_proofs<const POS: bool>(
        &self,
        group: &Group,
        text: &str,
        row: RowEvidence<'_>,
        scratch: &mut super::Scratch,
    ) {
        if POS {
            debug_assert!(!group.ascii_folded);
            let _ = row.visit(scratch.position_hits(
                group,
                text,
                self.direct_proofs(),
                false,
                std::convert::identity,
            ));
        } else {
            debug_assert!(group.presence_only());
            let mut present = self.presence_hits(group, scratch, false);
            let _ = row.visit(|pattern, _| present(pattern));
        }
    }
}

pub(crate) fn exists(texts: &[&str], compiled: &Compiled, output: &mut [bool]) {
    let Some((rules, batch, vector)) = eligible::<0>(texts, compiled) else {
        let Compiled::General(compiled) = compiled else {
            return map(texts, output, |text| compiled.is_match(text));
        };
        return compiled.batch_witness(
            texts,
            output,
            |text| compiled.is_match(text),
            |id| id.is_some(),
            |_, batch, rows, slots| batch.exists(rows, slots),
        );
    };
    if !vector {
        return batch.exists(texts, output);
    }
    batch.first(
        texts,
        output,
        |_| true,
        Some(|s: &str| rules.any_pattern(s)),
    );
}

pub(crate) fn find_any(texts: &[&str], compiled: &Compiled, output: &mut [Option<RuleId>]) {
    let Some((rules, batch, vector)) = eligible::<0>(texts, compiled) else {
        let Compiled::General(compiled) = compiled else {
            return map(texts, output, |text| compiled.find_any(text));
        };
        return compiled.batch_witness(
            texts,
            output,
            |text| compiled.find_any(text),
            |id| id.map(|i| compiled.rules[i].id()),
            |group, batch, rows, slots| {
                batch.first(
                    rows,
                    slots,
                    |pattern| Some(group.postings(pattern)[0].id),
                    None::<fn(&str) -> Option<usize>>,
                );
            },
        );
    };
    batch.first(
        texts,
        output,
        |pattern| Some(rules.id(pattern)),
        vector.then_some(|s: &str| rules.any_pattern(s)),
    );
}

pub(crate) fn find(texts: &[&str], compiled: &Compiled) -> Vec<Option<Match>> {
    let Some((rules, batch, _)) = eligible::<4>(texts, compiled) else {
        let fallback = || texts.iter().map(|text| compiled.find(text)).collect();
        let Compiled::General(compiled) = compiled else {
            return fallback();
        };
        if let Some(output) = compiled.aligned_literal_first(texts) {
            return output;
        }
        let Some(plan) = compiled.proof_rows::<true>(texts) else {
            return fallback();
        };
        let mut output = vec![None; texts.len()];
        compiled.batch_proofs(
            texts,
            plan,
            &mut output,
            |text, out| *out = compiled.find(text),
            |out, id, start, end| {
                if out
                    .as_ref()
                    .is_none_or(|old| (start, end, id) < (old.start, old.end, old.id))
                {
                    *out = Some(Match { id, start, end });
                }
            },
        );
        return output;
    };
    let mut output: Vec<_> = texts
        .iter()
        .map(|text| {
            if text.len() >= MIN_BLOCK_BYTES {
                compiled.find(text)
            } else {
                None
            }
        })
        .collect();
    batch.earliest(texts, |row, hit| {
        output[row] = Some(Match {
            id: rules.id(hit.pattern),
            start: hit.start,
            end: hit.end,
        });
    });
    output
}

pub(crate) fn collect<'t, T, const POS: bool>(
    texts: &[&'t str],
    compiled: &Compiled,
    output: &mut Vec<Vec<T>>,
    fallback: impl Fn(&'t str, &mut Vec<T>),
    result: impl Fn(RuleId, usize, usize) -> T,
) {
    output.resize_with(texts.len(), Vec::new);
    let Some((rules, batch, _)) = eligible::<1>(texts, compiled) else {
        // IDs settle at any hit. Positions require a single spelling
        // or proof that a later end cannot improve the first interval.
        if let Compiled::General(compiled) = compiled
            && let Some((group, batch)) = compiled.aligned_literals(texts)
            && (group.single_posting_literals()
                || (group.literal_only() && (!POS || compiled.first_literal_positions())))
        {
            let rules = &compiled.rules;
            for row in &mut *output {
                row.clear();
            }
            return aligned_tiles::<false, _>(
                group,
                texts,
                output,
                fallback,
                |active, slots, _| {
                    if let Some((masks, full)) = group.literal_masks() {
                        // A lane can refill while other rows still have pending
                        // suffixes. Each row owns its proof for the whole tile.
                        let mut proved = [0_u64; TILE];
                        batch.visit(active, |_, row, pattern, start, end| {
                            let mask = masks[pattern];
                            let new = mask & !proved[row];
                            proved[row] |= mask;
                            if POS {
                                for id in super::evaluate::mask_rules(group, new) {
                                    slots[row].push(result(rules[id].id(), start, end));
                                }
                            }
                            if proved[row] == full {
                                BatchAction::Retire
                            } else {
                                BatchAction::Continue
                            }
                        });
                        if !POS {
                            for (slot, mask) in slots.iter_mut().zip(proved) {
                                for id in super::evaluate::mask_rules(group, mask) {
                                    slot.push(result(rules[id].id(), 0, 0));
                                }
                            }
                        }
                        return;
                    }
                    if !group.single_posting_literals() {
                        return LITERAL_BITS.with_borrow_mut(|bits| {
                            let singles = group.single_subscribers();
                            batch.visit(active, |lane, row, pattern, start, end| {
                                // The first posting after a refill starts a fresh
                                // bitmap. Rule and spelling keys never overlap.
                                let seen = &mut bits.rules[lane];
                                let out = &mut slots[row];
                                if out.is_empty() {
                                    seen.begin(0);
                                }
                                if let Some(postings) = singles {
                                    let posting = postings[pattern];
                                    if seen.mark_growing(posting.rule().0) {
                                        out.push(result(posting.id, start, end));
                                    } else if batch.has_suffix(pattern)
                                        && !seen.mark_growing(rules.len() + pattern)
                                    {
                                        // Another spelling of this rule can expose a new
                                        // suffix. Only repeated spellings can skip a chain.
                                        return BatchAction::SkipSuffixes;
                                    }
                                } else {
                                    if !seen.mark_growing(pattern) {
                                        return BatchAction::SkipSuffixes;
                                    }
                                    for posting in group.postings(pattern) {
                                        if seen
                                            .mark_growing(group.literal_count() + posting.rule().0)
                                        {
                                            out.push(result(posting.id, start, end));
                                        }
                                    }
                                }
                                if out.len() == group.rules.len() {
                                    BatchAction::Retire
                                } else {
                                    BatchAction::Continue
                                }
                            })
                        });
                    }
                    collect_patterns(
                        active,
                        &batch,
                        slots,
                        group.rules.len(),
                        |row, pattern, start, end| {
                            for posting in group.postings(pattern) {
                                row.push(result(posting.id, start, end));
                            }
                        },
                    );
                },
            );
        }
        if let Compiled::General(compiled) = compiled
            && let Some(plan) = compiled.proof_rows::<POS>(texts)
        {
            for row in &mut *output {
                row.clear();
            }
            if !POS
                && mask_rows(
                    plan.group,
                    &plan.batch,
                    texts,
                    output,
                    &fallback,
                    |slot, mask| {
                        let rules = &compiled.rules;
                        for id in super::evaluate::mask_rules(plan.group, mask) {
                            slot.push(result(rules[id].id(), 0, 0));
                        }
                    },
                )
            {
                return;
            }
            return compiled.batch_proofs(texts, plan, output, fallback, |row, id, start, end| {
                row.push(result(id, start, end))
            });
        }
        for (slot, &doc) in output.iter_mut().zip(texts) {
            fallback(doc, slot);
        }
        return;
    };
    for (slot, &doc) in output.iter_mut().zip(texts) {
        if doc.len() >= MIN_BLOCK_BYTES {
            fallback(doc, slot);
        } else {
            slot.clear();
        }
    }
    collect_patterns(
        texts,
        &batch,
        output,
        rules.len(),
        |row, pattern, start, end| {
            row.push(result(rules.id(pattern), start, end));
        },
    );
}

// Every pattern emits one or more distinct rules. An empty row marks
// the first delivery after a lane refill, even when a prior row promoted
// its inline set to a bitmap.
fn collect_patterns<T>(
    texts: &[&str],
    batch: &BatchDfa<'_>,
    output: &mut [Vec<T>],
    rule_count: usize,
    emit: impl Fn(&mut Vec<T>, usize, usize, usize),
) {
    let deliver = |row: &mut Vec<T>, pattern, start, end| {
        emit(row, pattern, start, end);
        if row.len() == rule_count {
            BatchAction::Retire
        } else {
            BatchAction::Continue
        }
    };
    // Each spelling owns at least one rule. If all rules fit in one
    // word, the local pattern indices fit too. No scratch is needed.
    if rule_count <= u64::BITS as usize {
        let mut masks = [0_u64; 4];
        return batch.visit(texts, |lane, id, pattern, start, end| {
            let row = &mut output[id];
            let bit = 1_u64 << pattern;
            let prior = if row.is_empty() { 0 } else { masks[lane] };
            if prior & bit != 0 {
                return BatchAction::SkipSuffixes;
            }
            masks[lane] = prior | bit;
            deliver(row, pattern, start, end)
        });
    }
    LITERAL_BITS.with_borrow_mut(|bits| {
        let mut seen = bits
            .rules
            .each_mut()
            .map(|bits| Seen::new(rule_count, bits));
        batch.visit(texts, |lane, id, pattern, start, end| {
            let row = &mut output[id];
            if row.is_empty() {
                seen[lane].restart(pattern);
            } else if !seen[lane].insert(pattern) {
                return BatchAction::SkipSuffixes;
            }
            deliver(row, pattern, start, end)
        });
    });
}

#[cfg(test)]
#[path = "../../tests/unit/query/batch.rs"]
mod tests;
