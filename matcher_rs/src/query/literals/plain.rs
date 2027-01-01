use std::ops::ControlFlow;

use super::{LiteralBits, Seen};
use crate::{
    Match, RuleId,
    compiler::{PackedRules, PlainIndex, WindowGoal},
    query::Bitmap,
};

#[inline(never)]
fn visit_plain(
    rules: &PackedRules,
    text: &str,
    bitmap: &mut Bitmap,
    emit: &mut dyn FnMut(RuleId, std::ops::Range<usize>),
) {
    if let PlainIndex::Small(filter) = &rules.scan {
        return filter.visit(rules.patterns(), text, |h| {
            emit(rules.id(h.pattern), h.start..h.end)
        });
    }
    // Pattern indices are dense. Each has one fixed literal, so its first
    // end is also its first start and both output shapes share deduplication.
    if rules.len() <= 64
        && let PlainIndex::Search { index, .. } = &rules.scan
    {
        let missing = std::cell::Cell::new(u64::MAX >> (64 - rules.len()));
        let fresh = |id: usize| {
            let bit = 1u64 << id;
            if missing.get() & bit == 0 {
                return false;
            }
            missing.set(missing.get() & !bit);
            true
        };
        let mut deliver = |id, span| {
            emit(rules.id(id), span);
            if missing.get() == 0 {
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        };
        let Some(windows) = rules.windows(text, WindowGoal::All) else {
            let _ = index.distinct(text, fresh, deliver);
            return;
        };
        let mut hit = |id, span| {
            if fresh(id) {
                deliver(id, span)?;
            }
            ControlFlow::Continue(())
        };
        if let Some(base) = scan_windows(windows, rules, text, &mut hit) {
            let _: ControlFlow<()> = index.exhaustive(&text[base..], |id, span| {
                hit(id, base + span.start..base + span.end)
            });
        }
        return;
    }
    let mut seen = Seen::new(rules.len(), bitmap);
    let mut delivered = 0;
    let mut deliver = |id, span| {
        delivered += 1;
        emit(rules.id(id), span);
        if delivered == rules.len() {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    };
    let windows = rules.windows(text, WindowGoal::All);
    if windows.is_none()
        && let PlainIndex::Search { index, ascii, full } = &rules.scan
        && (ascii.is_none() || text.len() < crate::search::MIN_BLOCK_BYTES)
    {
        // Give four byte lanes at least one overlap width each. Keep
        // the scalar lead filter so a miss can skip unrelated scripts.
        let (scan, base) = if text.len() >= 4 * crate::search::MAX_OVERLAP_PATTERN
            && let Some(full) = full
        {
            let Some(base) = index.scalar_start(text) else {
                return;
            };
            (full, base)
        } else {
            (index, 0)
        };
        let _ = scan.distinct(
            &text[base..],
            |id| seen.insert(id),
            |id, span| deliver(id, base + span.start..base + span.end),
        );
        return;
    }
    let mut hit = |id, span| {
        if seen.insert(id) {
            deliver(id, span)?;
        }
        ControlFlow::Continue(())
    };
    let base = match windows {
        Some(w) => match scan_windows(w, rules, text, &mut hit) {
            Some(offset) => offset,
            None => return,
        },
        None => 0,
    };
    scan_plain(rules, &text[base..], |id, span| {
        hit(id, base + span.start..base + span.end)
    });
}

// A window may supply a word without its shorter suffixes. Share the
// caller's deduplication state, but never prune those suffixes on replay.
fn scan_windows(
    w: &crate::search::Windows,
    rules: &PackedRules,
    text: &str,
    hit: &mut dyn FnMut(usize, std::ops::Range<usize>) -> ControlFlow<()>,
) -> Option<usize> {
    w.scan(rules.patterns(), text, |h| {
        if hit(h.pattern, h.start..h.end).is_break() {
            0
        } else {
            usize::MAX
        }
    })
    .err()
}

fn scan_plain(
    rules: &PackedRules,
    text: &str,
    hit: impl FnMut(usize, std::ops::Range<usize>) -> ControlFlow<()>,
) {
    let _ = match &rules.scan {
        PlainIndex::Small(f) => f.index.exhaustive(text, hit),
        PlainIndex::Split(s) => s.visit(rules.patterns(), text, hit),
        PlainIndex::Prefix(prefix) => prefix.visit(rules.patterns(), text, hit),
        PlainIndex::Search {
            index,
            ascii: Some(ascii),
            ..
        } if text.len() >= crate::search::MIN_BLOCK_BYTES => index.visit_mixed(ascii, text, hit),
        PlainIndex::Search { index, .. } => index.exhaustive(text, hit),
    };
}

// The output itself holds the current row's evidence. Stale offsets
// from earlier queries are harmless because the ID must also match.
fn derive_results<T: Copy>(
    rules: &PackedRules,
    text: &str,
    bits: &mut LiteralBits,
    output: &mut Vec<T>,
    make: impl Fn(RuleId, std::ops::Range<usize>) -> T,
    read: impl Fn(T) -> (RuleId, std::ops::Range<usize>),
) {
    let start = output.len();
    let n = rules.len();
    let rows = &mut bits.rows;
    bits.nominees.clear();
    if rows.len() < n {
        rows.resize(n, 0);
    }
    let lookup = |rows: &[u32], hits: &[T], pattern: usize| {
        let (id, span) = read(*hits.get(rows[pattern] as usize)?);
        (id == rules.id(pattern)).then_some(span)
    };
    scan_plain(rules, text, |pattern, span| {
        if lookup(rows, &output[start..], pattern).is_none() {
            rows[pattern] = (output.len() - start) as u32;
            let mut link = rules.heads[pattern];
            while link != 0 {
                bits.nominees.push(link - 1);
                link = rules.derived[(link - 1) as usize].next;
            }
            output.push(make(rules.id(pattern), span));
            if output.len() - start == n {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    });
    let end = output.len();
    'rule: for &index in &bits.nominees {
        let i = index as usize;
        let rule = &rules.derived[i];
        let get = |&term: &u32| lookup(rows, &output[start..end], term as usize);
        let (required, veto) = rule.terms.split_at(rule.positive);
        let mut span = get(&required[0]).expect("the anchor nominated this rule");
        for term in &required[1..] {
            let Some(hit) = get(term) else {
                continue 'rule;
            };
            span.start = span.start.min(hit.start);
            span.end = span.end.max(hit.end);
        }
        if !veto.iter().any(|term| get(term).is_some()) {
            output.push(make(rules.id(n + i), span));
        }
    }
}

impl PackedRules {
    pub(in crate::query) fn first_literal(&self, text: &str) -> Option<Match> {
        let hit = self
            .windows(text, WindowGoal::First)
            .ok_or(0usize)
            .and_then(|windows| windows.first(self.patterns(), text, false))
            .unwrap_or_else(|base| {
                let text = &text[base..];
                let mut h = match &self.scan {
                    PlainIndex::Split(s) => s.first(self.patterns(), text),
                    PlainIndex::Prefix(prefix) => prefix.first(self.patterns(), text),
                    PlainIndex::Small(filter) => filter.first(self.patterns(), text),
                    PlainIndex::Search { index, .. } => index.plain_first(text),
                }?;
                h.start += base;
                h.end += base;
                Some(h)
            });
        hit.map(|hit| Match {
            id: self.id(hit.pattern),
            start: hit.start,
            end: hit.end,
        })
    }

    // Existence and witness queries need the same proof. Only the
    // witness query has to translate a pattern number to a rule ID.
    #[inline]
    pub(crate) fn any_pattern(&self, text: &str) -> Option<usize> {
        let text = if let Some(w) = self.windows(text, WindowGoal::Any) {
            match w.any(self.patterns(), text) {
                Ok(hit) => return hit,
                Err(base) => &text[base..],
            }
        } else {
            text
        };
        match &self.scan {
            PlainIndex::Split(s) => s.any(self.patterns(), text),
            PlainIndex::Prefix(prefix) => {
                prefix.first(self.patterns(), text).map(|hit| hit.pattern)
            }
            PlainIndex::Small(filter) => filter.any(self.patterns(), text),
            PlainIndex::Search { index, .. } => index.plain_any(text),
        }
    }

    pub(crate) fn plain_positions(
        &self,
        text: &str,
        bits: &mut LiteralBits,
        output: &mut Vec<crate::Match>,
    ) {
        if !self.derived.is_empty() {
            return derive_results(
                self,
                text,
                bits,
                output,
                |id, span| crate::Match {
                    id,
                    start: span.start,
                    end: span.end,
                },
                |hit| (hit.id, hit.start..hit.end),
            );
        }
        visit_plain(self, text, &mut bits.rules[0], &mut |id, span| {
            output.push(crate::Match {
                id,
                start: span.start,
                end: span.end,
            });
        });
    }

    pub(in crate::query) fn all_ids(
        &self,
        text: &str,
        bits: &mut LiteralBits,
        output: &mut Vec<RuleId>,
    ) {
        if !self.derived.is_empty() {
            return derive_results(self, text, bits, output, |id, _| id, |id| (id, 0..0));
        }
        visit_plain(self, text, &mut bits.rules[0], &mut |id, _| output.push(id))
    }
}
