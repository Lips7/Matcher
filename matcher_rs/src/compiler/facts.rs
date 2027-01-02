//! Equal conditions in the same views share one proof. Each rule registers
//! at one required fact and interprets its own positive and negative uses.
use super::{CompiledRule, CompiledSegment, Evidence, Items, RuleInput, Subscriber};
use crate::{Transform, syntax::Parsed};
use std::collections::BTreeMap;

// A completed fact can nominate a single rule with at most one
// remaining requirement and one veto. Keep the ID posting lists
// independent so ID-only queries never load position metadata.
#[derive(Clone, Copy)]
pub(crate) enum PositionCheck {
    Skip,
    Emit(crate::RuleId),
    Require(crate::RuleId, u32),
    Veto(crate::RuleId, u32),
    Both(crate::RuleId, u32, u32),
    General,
}

#[derive(Default)]
pub(crate) struct Facts {
    terms: Vec<usize>,
    heads: Vec<usize>,
    checks: Box<[PositionCheck]>,
    next: Vec<usize>,
    pub(crate) masks: Option<Box<RuleBlocks>>,
    pub(crate) pending: Box<[u64]>,
}

// Pack sixteen rules per word. In each four-bit field the low three
// bits are required facts, and the high bit represents any veto.
// Missing requirements start satisfied. Unused fields stay zero.
pub(crate) struct RuleBlocks {
    pub(crate) dense: Option<Box<super::masked::DenseBlocks>>,
    pub(crate) initial: Vec<u64>,
    pub(crate) hits: Vec<BlockHit>,
}

#[derive(Copy, Clone)]
pub(crate) struct BlockHit {
    pub(crate) word: usize,
    pub(crate) bits: u64,
    pub(crate) next: usize,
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

    // Resolve ownership before emitting the targets for this spelling.
    // Later alternatives must use the same facts as their first one.
    pub(super) fn targets(
        &mut self,
        chunk: &[(&str, Subscriber)],
        segments: &mut [CompiledSegment],
        members: &[usize],
        source: &RuleInput<'_>,
    ) -> Items<Evidence> {
        self.merge(chunk, segments, members, source.rules, source.parsed);
        let mut iter = chunk.iter().filter_map(|&(_, sub)| {
            let segment = &segments[sub.target()];
            (!segment.duplicate).then(|| Evidence {
                fact: self.terms[segment.edge],
                threshold: segment.threshold,
                negative: segment.negative,
                guard: sub.guard(),
                direct_owner: sub.direct(),
                scope: match source.rules[members[segment.local_rule.0]].transform {
                    Transform::NONE => super::Scope::Raw,
                    p if p.contains(Transform::DELETE) => super::Scope::Compact,
                    _ => super::Scope::Transformed,
                },
            })
        });
        let first = iter.next().expect("every pattern has a fact owner");
        if let Some(second) = iter.next() {
            let mut targets: Box<[_]> = [first, second].into_iter().chain(iter).collect();
            // Only the joined scanner can change delivery order.
            // Standalone groups preserve rule order for positional ties.
            if matches!(source.plan, super::EvaluationPlan::JointFold(_)) {
                targets.sort_by_key(|target| !target.direct_owner);
            }
            Items::Many(targets)
        } else {
            Items::One(first)
        }
    }

    // Alternatives are sorted. Intern a complete condition on its first
    // literal only. A partial overlap still contributes to the fanout.
    fn merge(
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
        // Only one nominee can use a direct check. Other rules may
        // still read the same fact as a requirement or veto.
        let checks = if u32::try_from(heads.len()).is_ok() {
            heads
                .iter()
                .map(|&i| {
                    let Some(rule) = rules.get(i) else {
                        return PositionCheck::Skip;
                    };
                    if next.get(i).is_some_and(|&n| n != usize::MAX) {
                        return PositionCheck::General;
                    }
                    let end = rules.get(i + 1).map_or(self.terms.len(), |r| r.term_start);
                    let id = rule.id();
                    match (rule.positive, &self.terms[rule.term_start + 1..end]) {
                        (1, []) => PositionCheck::Emit(id),
                        (2, &[b]) => PositionCheck::Require(id, b as u32),
                        (1, &[v]) => PositionCheck::Veto(id, v as u32),
                        (2, &[b, v]) => PositionCheck::Both(id, b as u32, v as u32),
                        _ => PositionCheck::General,
                    }
                })
                .collect()
        } else {
            // Keep the full-width posting lists for larger fact indices.
            Box::default()
        };
        Facts {
            terms: self.terms,
            heads,
            checks,
            next,
            masks: None,
            pending: Box::default(),
        }
    }
}

// The top bit identifies a fact sufficient to prove a rule on its own.
// The remaining bits select spellings. A collision only retains extra work.
pub(crate) const SUFFICIENT: u64 = 1 << 63;

#[inline]
pub(crate) fn spelling_bit(pattern: usize) -> u64 {
    1 << (pattern % 63)
}

impl Facts {
    pub(crate) fn position_check(&self, fact: usize) -> PositionCheck {
        self.checks
            .get(fact)
            .copied()
            .unwrap_or(PositionCheck::General)
    }

    // A verified occurrence can supply a rule's earliest start. Compile
    // the spellings that might still change that rule after all possible
    // earlier starts have been observed. Use the final remapped order.
    pub(super) fn prepare_pending(&mut self, rules: &[CompiledRule], group: &super::Group) {
        if group.index.dfa().is_none()
            || group.quads.is_some()
            || !rules.iter().any(|r| r.positive == 1 && !r.has_negative)
        {
            return;
        }
        let mut spellings = vec![0; self.heads.len()];
        let mut pending = vec![0; self.heads.len()];
        for (pattern, targets) in group.targets.iter().enumerate() {
            let bit = spelling_bit(pattern);
            for target in &**targets {
                spellings[target.fact] |= bit;
                // Even the earliest term may need further occurrences.
                if target.threshold > 1 {
                    pending[target.fact] |= bit;
                }
            }
        }
        for (id, rule) in rules.iter().enumerate() {
            let (positive, veto) = self.conditions(rules, id).split_at(rule.positive);
            if positive.len() == 1 && veto.is_empty() {
                pending[positive[0]] |= SUFFICIENT;
                continue;
            }
            // Union all other terms, including vetoes. Two linear passes
            // preserve bits shared between different conditions.
            let mut earlier = 0;
            for &fact in positive {
                pending[fact] |= earlier;
                earlier |= spellings[fact];
            }
            let mut later = veto.iter().fold(0, |bits, &f| bits | spellings[f]);
            for &fact in positive.iter().rev() {
                pending[fact] |= later;
                later |= spellings[fact];
            }
        }
        self.pending = pending.into_boxed_slice();
    }

    pub(super) fn rule_blocks(
        &self,
        rules: &[CompiledRule],
        dense_group: Option<&super::Group>,
    ) -> Option<RuleBlocks> {
        if self.terms.is_empty() || rules.iter().any(|r| r.positive > 3) {
            return None;
        }
        let mut initial = vec![0; rules.len().div_ceil(16)];
        // Group all uses of a fact within a word. In rule order only
        // the head can refer to the current word. Moving an older head
        // to the tail keeps the common single-word case at hits[fact].
        let empty = BlockHit {
            word: usize::MAX,
            bits: 0,
            next: usize::MAX,
        };
        let mut hits = vec![empty; self.heads.len()];
        let mut spans = vec![1usize; self.heads.len()];
        for (id, rule) in rules.iter().enumerate() {
            let word = id / 16;
            let base = (id % 16) * 4;
            for lane in rule.positive..3 {
                initial[word] |= 1u64 << (base + lane);
            }
            for (pos, &fact) in self.conditions(rules, id).iter().enumerate() {
                let lane = if pos >= rule.positive { 3 } else { pos };
                if hits[fact].bits != 0 && hits[fact].word != word {
                    // Even the first occurrence of a common term may prove
                    // nothing on its own. Keep the sparse nomination plan
                    // when a fact would update too many unrelated words.
                    spans[fact] += 1;
                    if spans[fact] > super::SHARED_FACT_FANOUT {
                        return None;
                    }
                    let next = hits.len();
                    hits.push(hits[fact]);
                    hits[fact] = BlockHit { next, ..empty };
                }
                hits[fact].word = word;
                hits[fact].bits |= 1u64 << (base + lane);
            }
        }
        hits.shrink_to_fit();
        let dense = dense_group
            .and_then(|group| super::masked::DenseBlocks::build(group, rules, &hits, &initial));
        Some(RuleBlocks {
            initial,
            hits,
            dense,
        })
    }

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
