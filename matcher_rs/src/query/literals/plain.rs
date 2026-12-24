use std::ops::ControlFlow;

use super::{LiteralBits, Seen};
use crate::{
    RuleId,
    compiler::{PackedRules, PlainIndex},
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
        let mut missing = u64::MAX >> (64 - rules.len());
        let _: ControlFlow<()> = index.exhaustive(text, |id, span| {
            let bit = 1u64 << id;
            if missing & bit != 0 {
                missing &= !bit;
                emit(rules.id(id), span);
                if missing == 0 {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        });
        return;
    }
    let mut seen = Seen::new(rules.len(), bitmap);
    let mut delivered = 0;
    let hit = |id, span| {
        if seen.insert(id) {
            delivered += 1;
            emit(rules.id(id), span);
            if delivered == rules.len() {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    };
    scan_plain(rules, text, hit);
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
    pub(crate) fn is_match(&self, text: &str) -> bool {
        match &self.scan {
            PlainIndex::Split(s) => s.is_match(self.patterns(), text),
            PlainIndex::Prefix(prefix) => prefix.first(self.patterns(), text).is_some(),
            PlainIndex::Small(filter) => filter.first(self.patterns(), text).is_some(),
            PlainIndex::Search { index, .. } => index.plain_any(text).is_some(),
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
        visit_plain(self, text, &mut bits.rules, &mut |id, span| {
            output.push(crate::Match {
                id,
                start: span.start,
                end: span.end,
            });
        });
    }

    pub(super) fn any_id(&self, text: &str) -> Option<RuleId> {
        match &self.scan {
            PlainIndex::Split(s) => s.any(self.patterns(), text),
            PlainIndex::Prefix(prefix) => {
                prefix.first(self.patterns(), text).map(|hit| hit.pattern)
            }
            PlainIndex::Small(filter) => filter.first(self.patterns(), text).map(|h| h.pattern),
            PlainIndex::Search { index, .. } => index.plain_any(text),
        }
        .map(|id| self.id(id))
    }

    pub(super) fn all_ids(&self, text: &str, bits: &mut LiteralBits, output: &mut Vec<RuleId>) {
        if !self.derived.is_empty() {
            return derive_results(self, text, bits, output, |id, _| id, |id| (id, 0..0));
        }
        if text.len() >= crate::search::MIN_BLOCK_BYTES
            && self.len() > 64
            && let PlainIndex::Search { index, .. } = &self.scan
            && let Some(blocks) = index.plain_blocks(text)
        {
            let mut seen = Seen::new(self.len(), &mut bits.rules);
            let mut remaining = self.len();
            let _ = blocks.literal_ends(|id, _| {
                if seen.insert(id) {
                    output.push(self.id(id));
                    remaining -= 1;
                    if remaining == 0 {
                        return ControlFlow::Break(());
                    }
                }
                ControlFlow::Continue(())
            });
            return;
        }
        visit_plain(self, text, &mut bits.rules, &mut |id, _| output.push(id))
    }
}
