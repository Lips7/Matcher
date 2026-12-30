use std::ops::{ControlFlow, Range};

use super::position::{Bounds, SegmentPosition};
use crate::{
    compiler::{Compiled, Group, LocalRuleIndex},
    views::{CACHE_BYTES, ProjectionBuffer},
};

// Only a new crossing advances a proof frontier. Either complete state
// lets a spelling retire once every subscriber accepts this occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Progress {
    Pending,
    Reached,
    Settled,
}

impl Progress {
    pub(super) fn advance(count: &mut u32, threshold: u32) -> Self {
        if *count >= threshold {
            return Self::Settled;
        }
        *count += 1;
        if *count == threshold {
            Self::Reached
        } else {
            Self::Pending
        }
    }
}

#[derive(Default)]
pub(super) struct Count {
    epoch: u32,
    value: u32,
}

impl Count {
    pub(super) fn reached(&self, epoch: u32, threshold: u32) -> bool {
        self.epoch == epoch && self.value >= threshold
    }

    pub(super) fn increment_until(&mut self, epoch: u32, threshold: u32) -> Progress {
        if self.epoch != epoch {
            self.epoch = epoch;
            self.value = 0;
        }
        Progress::advance(&mut self.value, threshold)
    }
}

// A fact is true for the document if its count succeeded in any one view.
// Each rule subscribes at one positive fact, so it is settled at most once.
#[derive(Default)]
pub(super) struct Ids {
    proved: Bitmap,
    nominations: Vec<usize>,
    // Complete joined scans only visit and reset words with evidence.
    words: Vec<u64>,
    touched: Vec<usize>,
    // One positive-only proof per missing fact is enough for a witness.
    // A collision only delays early termination, since the final pass
    // still visits all nominees.
    waiting: [(usize, usize); u32::BITS as usize],
    live: u32,
}

impl Ids {
    pub(super) fn clear(&mut self) {
        self.proved.begin(0);
        self.nominations.clear();
        self.live = 0;
    }

    pub(super) fn begin_masks(&mut self, count: usize) {
        self.clear();
        for index in self.touched.drain(..) {
            self.words[index] = 0;
        }
        if self.words.len() < count {
            self.words.resize(count, 0);
        }
    }

    #[inline(always)]
    pub(super) fn joined(
        &mut self,
        compiled: &Compiled,
        fact: usize,
        goal: super::stream::Goal,
        witness: bool,
    ) -> ControlFlow<usize> {
        if matches!(goal, super::stream::Goal::MaskedIds) {
            self.mask_fact(compiled, fact);
            ControlFlow::Continue(())
        } else {
            self.notify(compiled, fact, witness)
        }
    }

    #[inline]
    pub(super) fn mask_fact(&mut self, compiled: &Compiled, fact: usize) {
        let hits = &compiled.facts.masks.as_ref().unwrap().hits;
        let mut hit = hits[fact];
        // One word is an idempotent OR. Follow a shared chain at most
        // once, even when a frequent term has many subscribers.
        if hit.next != usize::MAX && !self.proved.mark_growing(fact) {
            return;
        }
        loop {
            let word = &mut self.words[hit.word];
            if *word == 0 {
                self.touched.push(hit.word);
            }
            *word |= hit.bits;
            if hit.next == usize::MAX {
                break;
            }
            hit = hits[hit.next];
        }
    }

    pub(super) fn masked_indices<'a>(
        &'a self,
        initial: &'a [u64],
    ) -> impl Iterator<Item = usize> + 'a {
        self.touched.iter().flat_map(|&block| {
            let word = self.words[block] | initial[block];
            super::evaluate::block_rules(block, word)
        })
    }

    #[inline]
    pub(super) fn notify(
        &mut self,
        compiled: &Compiled,
        fact: usize,
        witness: bool,
    ) -> ControlFlow<usize> {
        let facts = &compiled.facts;
        if !self.proved.mark_growing(fact) {
            return ControlFlow::Continue(());
        }
        let slot = fact % self.waiting.len();
        if witness && self.live & (1 << slot) != 0 {
            let (missing, id) = self.waiting[slot];
            if missing == fact {
                return ControlFlow::Break(id);
            }
        }
        if !facts.nominates(fact) {
            return ControlFlow::Continue(());
        }
        if witness {
            let rules = compiled.general_rules();
            for id in facts.nominees(fact) {
                let rule = &rules[id];
                if rule.has_negative {
                    continue;
                }
                if rule.positive == 1 {
                    return ControlFlow::Break(id);
                }
                let mut missing = facts.conditions(rules, id)[1..]
                    .iter()
                    .copied()
                    .filter(|&f| !self.proved.contains(f));
                let Some(need) = missing.next() else {
                    return ControlFlow::Break(id);
                };
                if missing.next().is_none() {
                    let slot = need % self.waiting.len();
                    self.waiting[slot] = (need, id);
                    self.live |= 1 << slot;
                }
            }
        }
        self.nominations.push(fact);
        ControlFlow::Continue(())
    }

    pub(super) fn matching_indices<'a>(
        &'a self,
        compiled: &'a Compiled,
    ) -> impl Iterator<Item = usize> + 'a {
        let rules = compiled.general_rules();
        let facts = &compiled.facts;
        self.nominations
            .iter()
            .flat_map(move |&fact| facts.nominees(fact))
            .filter(move |&id| {
                let rule = &rules[id];
                if rule.positive == 1 && !rule.has_negative {
                    return true;
                }
                let (required, veto) = facts.conditions(rules, id).split_at(rule.positive);
                required[1..].iter().all(|&f| self.proved.contains(f))
                    && !veto.iter().any(|&f| self.proved.contains(f))
            })
    }
}

// Store only the cuts, one bit per compact byte through the last deletion.
// End-ordered scans need the most recent cut strictly inside a hit.
#[derive(Default)]
pub(super) struct Gaps(Vec<u64>);

impl Gaps {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn insert(&mut self, cut: usize) {
        let word = cut / 64;
        if self.0.len() <= word {
            self.0.resize(word + 1, 0);
        }
        self.0[word] |= 1 << (cut % 64);
    }

    pub(super) fn clear(&mut self) {
        if self.0.capacity() > CACHE_BYTES / size_of::<u64>() {
            self.0 = Vec::new();
        } else {
            self.0.clear();
        }
    }

    pub(super) fn gap_test(&self) -> impl FnMut(&Range<usize>) -> bool + '_ {
        let mut word = 0;
        let mut last = 0;
        move |span| {
            while let Some(&bits) = self.0.get(word) {
                let end = span.end - word * 64;
                let before = if end < 64 {
                    bits & ((1 << end) - 1)
                } else {
                    bits
                };
                if before != 0 {
                    last = word * 64 + before.ilog2() as usize;
                }
                if end < 64 {
                    break;
                }
                word += 1;
            }
            span.start < last
        }
    }
}

#[derive(Default)]
pub(crate) struct Scratch {
    pub(super) projection: ProjectionBuffer,
    pub(super) ids: Ids,
    pub(super) gaps: Gaps,
    pub(super) view_epoch: u32,
    pub(super) anchors: Vec<LocalRuleIndex>,
    pub(super) segments: Vec<Count>,
    pub(super) patterns: Bitmap,
    pub(super) positions: Slots<SegmentPosition>,
    pub(super) ranges: Slots<Bounds>,
    routes: Vec<Count>,
}

impl Scratch {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(super) fn begin_terms(&mut self, count: usize) -> u32 {
        self.view_epoch = self.view_epoch.wrapping_add(1);
        if self.view_epoch == 0 {
            self.segments.clear();
            self.routes.clear();
            self.view_epoch = 1;
        }
        self.anchors.clear();
        if self.segments.len() < count {
            self.segments.resize_with(count, Count::default);
        }
        self.view_epoch
    }

    pub(super) fn begin_group(&mut self, group: &Group, len: usize) -> u32 {
        let epoch = self.begin_terms(0);
        if len < 64 || group.limits.is_empty() {
            return 0;
        }
        if self.routes.len() < group.limits.len() {
            self.routes.resize_with(group.limits.len(), Count::default);
        }
        epoch
    }

    #[inline]
    pub(super) fn count(&mut self, fact: usize, threshold: u32) -> bool {
        self.record_count(fact, threshold) == Progress::Reached
    }

    #[inline]
    pub(super) fn record_count(&mut self, fact: usize, threshold: u32) -> Progress {
        if self.segments.len() <= fact {
            self.segments.resize_with(fact + 1, Count::default);
        }
        self.segments[fact].increment_until(self.view_epoch, threshold)
    }

    // Every unguarded subscriber has received enough occurrences of this
    // pattern once the largest threshold in its posting list is reached.
    #[inline]
    pub(super) fn saturated(&mut self, group: &Group, pattern: usize) -> bool {
        let Some(&Some(route)) = group.route_slots.get(pattern) else {
            return false;
        };
        let i = route.get() - 1;
        self.routes[i].increment_until(self.view_epoch, group.limits[i]) == Progress::Settled
    }
}

#[derive(Default)]
pub(crate) struct LiteralBits {
    pub(super) rows: Vec<u32>,
    pub(super) nominees: Vec<u32>,
    pub(super) rules: [Bitmap; 4],
    pub(super) facts: Bitmap,
}

// Sparse queries use an inline set before acquiring a reusable bitmap.
pub(crate) struct Seen<'a> {
    len: usize,
    // IDs are indices below len, so usize::MAX is always a free slot.
    inline: [usize; 4],
    used: usize,
    bitmap: &'a mut Bitmap,
}

impl<'a> Seen<'a> {
    pub(crate) fn new(len: usize, bitmap: &'a mut Bitmap) -> Self {
        Self {
            len,
            inline: [usize::MAX; 4],
            used: 0,
            bitmap,
        }
    }

    // The next promotion advances the generation before consulting the bitmap.
    pub(crate) fn restart(&mut self, first: usize) {
        self.inline = [first, usize::MAX, usize::MAX, usize::MAX];
        self.used = 1;
    }

    // Keep promotion and bitmap updates out of each monomorphized scan loop.
    #[inline(never)]
    pub(crate) fn insert(&mut self, id: usize) -> bool {
        if self.used > self.inline.len() {
            return self.bitmap.mark(id);
        }
        // Compare all four slots with a fixed-width membership check.
        if self.inline.contains(&id) {
            return false;
        }
        if let Some(next) = self.inline.get_mut(self.used) {
            *next = id;
            self.used += 1;
            return true;
        }
        self.promote();
        self.bitmap.mark(id)
    }

    #[cold]
    #[inline(never)]
    fn promote(&mut self) {
        self.bitmap.begin(self.len);
        for id in self.inline {
            self.bitmap.mark(id);
        }
        self.used += 1;
    }
}

// Each word is cleared on first use in its generation. Only promotion
// needs a new generation, so sparse results do not touch the bitmap.
#[derive(Default)]
pub(crate) struct Bitmap {
    generation: u32,
    // (generation, membership bits) for consecutive groups of 32 IDs.
    words: Vec<(u32, u32)>,
}

impl Bitmap {
    pub(crate) fn begin(&mut self, len: usize) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.words.fill((0, 0));
            self.generation = 1;
        }
        let words = len.div_ceil(32);
        if self.words.len() < words {
            self.words.resize(words, (0, 0));
        }
    }

    #[inline]
    pub(crate) fn contains(&self, id: usize) -> bool {
        self.words
            .get(id / 32)
            .is_some_and(|&(epoch, bits)| epoch == self.generation && bits & (1 << (id % 32)) != 0)
    }

    #[inline]
    pub(crate) fn mark_growing(&mut self, id: usize) -> bool {
        if id / 32 >= self.words.len() {
            self.words.resize(id / 32 + 1, (0, 0));
        }
        self.mark(id)
    }

    #[inline]
    fn mark(&mut self, id: usize) -> bool {
        self.mark_bits(id / 32, 1 << (id % 32)) != 0
    }

    // Each pattern owns two adjacent bits in one word. Bit zero
    // settles ordinary subscribers, bit one deletion-tolerant ones.
    #[inline]
    pub(super) fn mark_scopes(&mut self, pattern: usize, gap: bool) -> u32 {
        let word = pattern / 16;
        if word >= self.words.len() {
            self.words.resize(word + 1, (0, 0));
        }
        let shift = 2 * (pattern % 16);
        self.mark_bits(word, (3 - u32::from(gap)) << shift) >> shift
    }

    #[inline]
    fn mark_bits(&mut self, word: usize, mask: u32) -> u32 {
        let slot = &mut self.words[word];
        let old = if slot.0 == self.generation { slot.1 } else { 0 };
        *slot = (self.generation, old | mask);
        mask & !old
    }
}

// A sparse set. Only the active entries own values. Clearing the entries
// invalidates every old index because lookup also checks the stored ID.
#[derive(Default)]
pub(super) struct Slots<T> {
    index: Vec<usize>,
    entries: Vec<(usize, T)>,
}

impl<T: Default> Slots<T> {
    pub(super) fn clear(&mut self) {
        self.entries.clear();
    }

    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn slot(&self, id: usize) -> Option<usize> {
        let at = *self.index.get(id)?;
        (self.entries.get(at)?.0 == id).then_some(at)
    }

    pub(super) fn get(&self, id: usize) -> Option<&T> {
        self.slot(id).map(|at| &self.entries[at].1)
    }

    pub(super) fn entry_or_default(&mut self, id: usize) -> &mut T {
        let at = self.slot(id).unwrap_or_else(|| {
            if id >= self.index.len() {
                self.index.resize(id + 1, usize::MAX);
            }
            let at = self.entries.len();
            self.index[id] = at;
            self.entries.push((id, T::default()));
            at
        });
        &mut self.entries[at].1
    }

    pub(super) fn drain(&mut self) -> impl Iterator<Item = (usize, T)> + '_ {
        self.entries.drain(..)
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (usize, &T)> + '_ {
        self.entries.iter().map(|(id, value)| (*id, value))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/query/scratch.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/unit/query/seen.rs"]
mod seen_tests;

#[cfg(test)]
#[path = "../../tests/unit/query/slots.rs"]
mod slots_tests;
