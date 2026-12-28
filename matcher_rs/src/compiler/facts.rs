//! Equal conditions in the same views share one proof. Each rule registers
//! at one required fact and interprets its own positive and negative uses.
use super::{CompiledRule, CompiledSegment, Subscriber};
use crate::{Transform, syntax::Parsed};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Facts {
    terms: Vec<usize>,
    heads: Vec<usize>,
    next: Vec<usize>,
}

pub(super) struct Layout {
    scopes: Vec<(Transform, Option<Transform>)>,
    count: usize,
    pub(super) terms: Vec<usize>,
    fanout: Vec<usize>,
}

impl Layout {
    pub(super) fn new(scopes: Vec<(Transform, Option<Transform>)>, count: usize) -> Self {
        Self {
            scopes,
            count,
            terms: Vec::new(),
            fanout: Vec::new(),
        }
    }

    // Size before identical facts are interned. Independent plans can
    // shortcut repeated terms even when they share one counter.
    pub(super) fn max_fanout(&self) -> usize {
        self.fanout.iter().copied().max().unwrap_or(0)
    }

    pub(super) fn restart(&mut self) {
        self.terms.clear();
        self.fanout.clear();
    }

    // Local anchors never read this table. Mixed dictionaries still need
    // slots for literal rules whose proofs can arrive in multiple views.
    pub(super) fn prepare(&mut self) {
        self.terms.resize(self.count, usize::MAX);
    }

    // An edge can be visited again while building a companion, a merged
    // identity group or an ASCII subset. Its fact ID must stay unchanged.
    fn assign(&mut self, edge: usize) -> usize {
        if self.terms[edge] == usize::MAX {
            self.terms[edge] = self.fanout.len();
            self.fanout.push(1);
        }
        self.terms[edge]
    }

    // Alternatives are sorted. Intern a complete condition on its first
    // literal only. A partial overlap still contributes to the fanout.
    pub(super) fn merge(
        &mut self,
        chunk: &[(&str, Subscriber)],
        segments: &mut [CompiledSegment],
        members: &[usize],
        rules: &[CompiledRule],
        parsed: &[Parsed<'_>],
    ) {
        if let [(_, sub)] = chunk {
            // New facts start at fanout one.
            self.assign(segments[sub.target()].edge);
            return;
        }
        let mut first = None;
        let mut shared = BTreeMap::new();
        for &(text, sub) in chunk {
            let segment = &mut segments[sub.target()];
            let edge = segment.edge;
            if !segment.unique {
                let rule = members[segment.local_rule.0];
                let alts = &*parsed[rule][edge - rules[rule].term_start].alternatives;
                if alts[0].literal == text {
                    let key = (self.scopes[rule], alts, segment.threshold);
                    // A common literal often has just one condition across
                    // all its subscribers. Only index additional conditions.
                    let owner = match first {
                        None => {
                            first = Some((key, edge));
                            edge
                        }
                        Some((first_key, owner)) if first_key == key => owner,
                        Some(_) => *shared.entry(key).or_insert(edge),
                    };
                    if owner != edge {
                        // The first subscriber in this particular group owns
                        // the count, even if reduction pruned an earlier rule.
                        debug_assert!(
                            self.terms[edge] == usize::MAX || self.terms[edge] == self.terms[owner]
                        );
                        self.terms[edge] = self.terms[owner];
                        segment.duplicate = true;
                    }
                }
            }
            let fact = self.assign(edge);
            self.fanout[fact] = self.fanout[fact].max(chunk.len());
        }
    }

    pub(super) fn finish(mut self, rules: &[CompiledRule]) -> Facts {
        if self.terms.is_empty() {
            return Facts::default();
        }
        // Rules in literal-only groups have no segment counters.
        for edge in 0..self.terms.len() {
            self.assign(edge);
        }
        let mut heads = self.fanout;
        heads.shrink_to_fit();
        // A common alternative can activate many otherwise distinct
        // conditions. Start with the smallest maximum posting list.
        for r in rules {
            if r.positive == 1 {
                continue;
            }
            let positive = &mut self.terms[r.term_start..][..r.positive];
            let least = (0..positive.len())
                .min_by_key(|&i| heads[positive[i]])
                .unwrap();
            positive.swap(0, least);
        }
        heads.fill(usize::MAX);
        // Only shared nominations need links. Walk backwards so the
        // first collision determines the entire required prefix.
        let mut next = Vec::new();
        for (id, r) in rules.iter().enumerate().rev() {
            let first = self.terms[r.term_start];
            let tail = std::mem::replace(&mut heads[first], id);
            if tail != usize::MAX {
                if next.is_empty() {
                    next.resize(id + 1, usize::MAX);
                }
                next[id] = tail;
            }
        }
        Facts {
            terms: self.terms,
            heads,
            next,
        }
    }
}

impl Facts {
    pub(crate) fn conditions(&self, rules: &[CompiledRule], id: usize) -> &[usize] {
        let end = rules
            .get(id + 1)
            .map_or(self.terms.len(), |rule| rule.term_start);
        &self.terms[rules[id].term_start..end]
    }

    // A literal-only matcher needs no incidence table. Its rule IDs
    // already name distinct facts when combining position results.
    pub(crate) fn literal(&self, rules: &[CompiledRule], id: usize) -> usize {
        if self.terms.is_empty() {
            id
        } else {
            self.terms[rules[id].term_start]
        }
    }

    pub(crate) fn nominates(&self, fact: usize) -> bool {
        self.heads[fact] != usize::MAX
    }

    pub(crate) fn nominees(&self, fact: usize) -> impl Iterator<Item = usize> + '_ {
        let first = if self.heads.is_empty() {
            fact
        } else {
            self.heads[fact]
        };
        std::iter::successors((first != usize::MAX).then_some(first), |&r| {
            self.next.get(r).copied().filter(|&n| n != usize::MAX)
        })
    }
}
