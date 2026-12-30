use crate::{
    Match, RuleId,
    compiler::{Compiled, Group, Scope},
    query::{LITERAL_BITS, Seen},
    search::{BatchAction, BatchDfa, MIN_BLOCK_BYTES, MIN_EVIDENCE_BYTES, RowEvidence},
};

fn map<'a, T>(texts: &[&'a str], output: &mut [T], mut f: impl FnMut(&'a str) -> T) {
    for (slot, &text) in output.iter_mut().zip(texts) {
        *slot = f(text);
    }
}

impl Compiled {
    // General queries share one scratch borrow per batch.
    fn batch_witness<T: Default + PartialEq>(
        &self,
        texts: &[&str],
        output: &mut [T],
        literal: impl Fn(&str) -> T,
        project: impl Fn(Option<RuleId>) -> T,
    ) {
        if self.literal_queries() {
            if let Some((group, batch)) = self.aligned_literals(texts) {
                let rules = self.general_rules();
                return aligned_tiles(
                    group,
                    texts,
                    output,
                    |text, slot| *slot = literal(text),
                    |active, slots| {
                        batch.first(
                            active,
                            slots,
                            |pattern| project(Some(rules[group.first_subscriber(pattern).0].id())),
                            None::<fn(&str) -> Option<usize>>,
                        );
                    },
                );
            }
            return map(texts, output, literal);
        }
        super::SCRATCH.with_borrow_mut(|scratch| {
            map(texts, output, |text| {
                if text.is_empty() {
                    return project(None);
                }
                project(self.any(text, scratch))
            });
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
    let rules = compiled.plain_rules()?;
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
    if vector && rules.prefer_rows(texts) {
        return None;
    }
    Some((rules, batch, vector))
}

// Preserve row numbers for ragged batches. Finish projected rows before
// the DFA borrows any scratch space that the fallback can also use.
fn aligned_tiles<'t, T>(
    group: &Group,
    texts: &[&'t str],
    output: &mut [T],
    fallback: impl Fn(&'t str, &mut T),
    scan: impl Fn(&[&'t str], &mut [T]),
) {
    for (rows, slots) in texts.chunks(TILE).zip(output.chunks_mut(TILE)) {
        let needs_row = |text: &str| {
            text.len() >= MIN_EVIDENCE_BYTES
                || (group.ascii_folded && !crate::views::only_ascii_case_changes(text))
        };
        // Forward a whole tile when all rows already have source offsets.
        let Some(first) = rows.iter().position(|text| needs_row(text)) else {
            scan(rows, slots);
            continue;
        };
        let mut active = [""; TILE];
        active[..first].copy_from_slice(&rows[..first]);
        fallback(rows[first], &mut slots[first]);
        for i in first + 1..rows.len() {
            if needs_row(rows[i]) {
                fallback(rows[i], &mut slots[i]);
            } else {
                active[i] = rows[i];
            }
        }
        scan(&active[..rows.len()], slots);
    }
}

impl Compiled {
    fn aligned_literals(&self, texts: &[&str]) -> Option<(&Group, BatchDfa<'_>)> {
        if texts.len() < MIN_BATCH || !self.literal_queries() {
            return None;
        }
        let [group] = self.groups.as_slice() else {
            return None;
        };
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
        let rules = self.general_rules();
        let mut output = vec![None; texts.len()];
        aligned_tiles(
            group,
            texts,
            &mut output,
            |text, slot| *slot = self.find(text),
            |active, slots| {
                batch.earliest(active, |i, hit| {
                    slots[i] = Some(Match {
                        id: rules[group.first_subscriber(hit.pattern).0].id(),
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
    fn proof_rows(&self, texts: &[&str]) -> Option<(&Group, BatchDfa<'_>)> {
        if texts.len() < MIN_BATCH || self.literal_queries() || self.direct_majority().is_some() {
            return None;
        }
        let group = self
            .joint_fold()
            .or_else(|| self.combined_index())
            .or_else(|| {
                let [group] = self.groups.as_slice() else {
                    return None;
                };
                (!group.literal_only() && group.local_anchors().is_none()).then_some(group)
            })?;
        if (!group.ascii_folded && group.pipeline != crate::Transform::NONE)
            || group.quads.is_some()
            // A folded hit can fail a raw spelling check. It cannot
            // retire all subscribers of the folded key at once.
            || (group.ascii_folded && !group.limits.is_empty())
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

    // Interleave independent rows only when DFA end offsets are source
    // offsets. ASCII case changes also preserve both word boundaries.
    // Finish one document at a time so counters and vetoes stay local.
    #[inline(never)]
    fn batch_proofs<'a, const POS: bool, T>(
        &self,
        texts: &[&'a str],
        plan: (&Group, BatchDfa<'_>),
        output: &mut [T],
        fallback: impl Fn(&'a str, &mut T),
        mut emit: impl FnMut(&mut T, RuleId, usize, usize),
    ) {
        let (group, batch) = plan;
        let eligible = |text: &str| {
            text.len() < MIN_EVIDENCE_BYTES
                && !(group.requires_non_ascii && text.is_ascii())
                && (!group.ascii_folded || crate::views::only_ascii_case_changes(text))
        };
        batch.evidence(texts, eligible, |i, row| {
            let text = texts[i];
            let slot = &mut output[i];
            let Some(row) = row else {
                return fallback(text, slot);
            };
            super::SCRATCH.with_borrow_mut(|scratch| {
                if POS {
                    scratch.ranges.clear();
                } else {
                    scratch.ids.clear();
                }
                if !group.limits.is_empty() {
                    self.shared_proofs::<POS>(group, text, row, scratch);
                } else {
                    scratch.begin_terms(0);
                    if POS {
                        scratch.positions.clear();
                    }
                    let _ = row.visit(|pattern, span| {
                        let mut raw = None;
                        group.dispatch(text, pattern, &span, |target| {
                            if group.ascii_folded
                                && target.scope == Scope::Raw
                                && !*raw.get_or_insert_with(|| {
                                    if let Some(Some(word)) = group.raw_words.get(pattern) {
                                        text[span.clone()] == **word
                                    } else {
                                        !text.as_bytes()[span.clone()]
                                            .iter()
                                            .any(u8::is_ascii_uppercase)
                                    }
                                })
                            {
                                return std::ops::ControlFlow::Continue(());
                            }
                            if POS {
                                scratch.record_position(target, &span);
                            } else if target.threshold == 1
                                || scratch.count(target.fact, target.threshold)
                            {
                                scratch.ids.notify(self, target.fact, false)?;
                            }
                            std::ops::ControlFlow::Continue(())
                        })
                    });
                }
                if POS {
                    scratch.finish_positions();
                    self.emit_positions(scratch, |h| emit(slot, h.id, h.start, h.end));
                } else {
                    let rules = self.general_rules();
                    for j in scratch.ids.matching_indices(self) {
                        emit(slot, rules[j].id(), 0, 0);
                    }
                }
            });
        });
    }

    // A raw dictionary with shared spellings can reuse the exact
    // single-view consumers, including the positional proof horizon.
    #[inline(never)]
    fn shared_proofs<const POS: bool>(
        &self,
        group: &Group,
        text: &str,
        row: RowEvidence<'_>,
        scratch: &mut super::Scratch,
    ) {
        debug_assert!(!group.ascii_folded);
        if POS {
            let _ = row.visit(scratch.position_hits(
                group,
                text,
                text.len(),
                self.direct_proofs(),
                false,
                std::convert::identity,
            ));
        } else {
            debug_assert!(group.presence_only);
            let mut present = self.presence_hits(group, scratch, false);
            let _ = row.visit(|pattern, _| present(pattern));
        }
    }
}

pub(crate) fn exists(texts: &[&str], compiled: &Compiled, output: &mut [bool]) {
    let Some((rules, batch, vector)) = eligible::<0>(texts, compiled) else {
        return compiled.batch_witness(
            texts,
            output,
            |text| compiled.is_match(text),
            |id| id.is_some(),
        );
    };
    if !vector {
        return batch.exists(texts, output);
    }
    batch.first(
        texts,
        output,
        |_| true,
        Some(|s: &str| rules.any_pattern::<true>(s)),
    );
}

pub(crate) fn find_any(texts: &[&str], compiled: &Compiled, output: &mut [Option<RuleId>]) {
    let Some((rules, batch, vector)) = eligible::<0>(texts, compiled) else {
        return compiled.batch_witness(texts, output, |text| compiled.find_any(text), |id| id);
    };
    batch.first(
        texts,
        output,
        |pattern| Some(rules.id(pattern)),
        vector.then_some(|s: &str| rules.any_pattern::<true>(s)),
    );
}

pub(crate) fn find(texts: &[&str], compiled: &Compiled) -> Vec<Option<Match>> {
    let Some((rules, batch, _)) = eligible::<4>(texts, compiled) else {
        if let Some(output) = compiled.aligned_literal_first(texts) {
            return output;
        }
        let Some(plan) = compiled.proof_rows(texts) else {
            return texts.iter().map(|text| compiled.find(text)).collect();
        };
        let mut output = vec![None; texts.len()];
        compiled.batch_proofs::<true, _>(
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
        // A rule with competing alternatives may need a later end
        // to get an earlier start. A single spelling settles at its
        // first end, including every alias of the same pattern.
        if let Some((group, batch)) = compiled.aligned_literals(texts)
            && group.single_posting_literals()
        {
            let rules = compiled.general_rules();
            for row in &mut *output {
                row.clear();
            }
            return aligned_tiles(group, texts, output, fallback, |active, slots| {
                collect_patterns(
                    active,
                    &batch,
                    slots,
                    rules.len(),
                    |row, pattern, start, end| {
                        for id in group.pattern_rules(pattern) {
                            row.push(result(rules[id.0].id(), start, end));
                        }
                    },
                );
            });
        }
        // Counted or guarded IDs still need the ordinary route checks.
        if let Some(plan) = compiled.proof_rows(texts)
            && (POS || plan.0.limits.is_empty() || plan.0.presence_only)
        {
            for row in &mut *output {
                row.clear();
            }
            if !POS && let Some(scan) = plan.0.aligned_masks() {
                let (group, batch) = plan;
                let rules = compiled.general_rules();
                return aligned_tiles(group, texts, output, fallback, |active, slots| {
                    // Lanes refill independently. Keep the proof with the row
                    // and consume every suffix, including later exact aliases.
                    let mut proofs = [scan.begin(); TILE];
                    batch.visit(active, |_, row, pattern, start, end| {
                        if scan
                            .record(&mut proofs[row], active[row], pattern, start..end)
                            .is_break()
                        {
                            BatchAction::Retire
                        } else {
                            BatchAction::Continue
                        }
                    });
                    for ((proof, slot), text) in proofs.iter().zip(slots).zip(active) {
                        // Empty placeholders have already gone through fallback.
                        if !text.is_empty() {
                            for id in super::evaluate::mask_rules(group, proof.proved()) {
                                slot.push(result(rules[id].id(), 0, 0));
                            }
                        }
                    }
                });
            }
            return compiled.batch_proofs::<POS, _>(
                texts,
                plan,
                output,
                fallback,
                |row, id, start, end| row.push(result(id, start, end)),
            );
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
            emit(row, pattern, start, end);
            if row.len() == rule_count {
                BatchAction::Retire
            } else {
                BatchAction::Continue
            }
        });
    });
}

#[cfg(test)]
#[path = "../../tests/unit/query/batch.rs"]
mod tests;
