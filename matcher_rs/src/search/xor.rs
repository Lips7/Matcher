//! A sparse trie built directly into XOR-addressed sibling groups.
use std::collections::VecDeque;
use std::ops::{ControlFlow, Range};

use super::Hit;

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Node {
    parent: u32,
    base: u32,
    fail: u32,
    output: u32,
}

const VACANT: Node = Node {
    parent: NONE,
    base: NONE,
    fail: 0,
    output: NONE,
};

struct Pattern {
    len: u32,
    next: u32,
}

pub(crate) struct Trie<const SCALAR: bool> {
    labels: Vec<u16>,
    initials: u32,
    dense: Option<Box<Rows>>,
    nodes: Vec<Node>,
    depths: Vec<u32>,
    patterns: Vec<Pattern>,
}

// Non-accepting transitions carry the next row offset directly. An
// accepting transition carries a complemented index into the reports.
// Only an inherited output may still have an earlier start in flight.
struct Rows {
    cells: Vec<u32>,
    reports: Vec<Report>,
}

#[derive(Clone, Copy)]
enum Prefix {
    // The output starts at the earliest live prefix. Store its byte length.
    Terminal(u32),
    // More input can still improve this match. Retain the trie state.
    Live(u32),
    Project,
}

struct Report {
    prefix: Prefix,
    output: u32,
    row: u32,
}

// Only BMP scalars have labels. A supplementary scalar can still
// introduce a symbol in the dictionary after normalization.
#[inline]
fn scalar_label<const ALIAS: bool>(labels: &[u16], ch: char) -> u16 {
    if let Some(&label) = labels.get(ch as usize) {
        label
    } else if ALIAS && crate::views::is_normalization_key(ch) {
        PROJECT
    } else {
        0
    }
}

impl Rows {
    fn build<const S: bool>(trie: &Trie<S>, stride: usize) -> Option<Box<Self>> {
        // Reserve the same space as the auxiliary byte DFA. Check the
        // actual number of rows before allocating the construction map.
        let nodes = &trie.nodes;
        let size = nodes
            .iter()
            .filter(|n| n.base != NONE)
            .count()
            .checked_mul(stride)?;
        if size > super::plan::AUX_DFA_TRANSITION_BYTES / size_of::<u32>() {
            return None;
        }
        let mut live: Vec<_> = nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| (n.parent != NONE).then_some(i))
            .collect();
        live.sort_unstable_by_key(|&i| trie.depths[i]);
        let mut offsets = vec![0; nodes.len()];
        let mut cells = vec![0; size];
        let mut reports = Vec::new();
        let mut next = 0;

        // Both parents and failure links are strictly shallower. Leaves
        // have no edges of their own and can reuse the entire failure row.
        for &i in &live {
            let node = nodes[i];
            let row = if node.base == NONE {
                offsets[node.fail as usize]
            } else {
                let row = next;
                next += stride as u32;
                row
            };
            offsets[i] = row;
            if i == 0 {
                continue;
            }
            let parent = node.parent as usize;
            let label = nodes[parent].base ^ i as u32;
            cells[(offsets[parent] + label) as usize] = if node.output == NONE {
                // A non-accepting child must be a non-root internal node.
                // Zero therefore remains available for missing edges.
                row
            } else {
                let index = reports.len() as u32;
                let len = trie.patterns[node.output as usize].len;
                reports.push(Report {
                    prefix: if trie.depths[i] == len {
                        Prefix::Terminal(len)
                    } else {
                        Prefix::Live(i as u32)
                    },
                    output: node.output,
                    row,
                });
                !index
            };
        }
        // The root already has zeros at missing edges. Complete every
        // deeper row from its completed fallback, preserving direct edges.
        for &i in live.iter().skip(1) {
            let node = nodes[i];
            if node.base != NONE {
                let base = offsets[i] as usize;
                let fail = offsets[node.fail as usize] as usize;
                for k in 1..stride {
                    if cells[base + k] == 0 {
                        cells[base + k] = cells[fail + k];
                    }
                }
            }
        }
        Some(Box::new(Self { cells, reports }))
    }

    #[inline]
    fn walk<'r, const ALIAS: bool, B>(
        &'r self,
        labels: &[u16],
        text: &str,
        mut visit: impl FnMut(Option<&'r Report>, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut chars = text.chars();
        let mut row = 0;
        loop {
            match self.next_report::<ALIAS>(labels, &mut chars, row) {
                ControlFlow::Break(width) => {
                    return visit(None, text.len() - chars.as_str().len() - width);
                }
                ControlFlow::Continue(None) => return ControlFlow::Continue(()),
                ControlFlow::Continue(Some(report)) => {
                    visit(Some(report), text.len() - chars.as_str().len())?;
                    row = report.row;
                }
            }
        }
    }

    // Consumers share the transition loop. Only an accepting state,
    // a projection barrier or the end of the input returns to the caller.
    #[inline(never)]
    fn next_report<const ALIAS: bool>(
        &self,
        labels: &[u16],
        chars: &mut std::str::Chars<'_>,
        mut state: u32,
    ) -> ControlFlow<usize, Option<&Report>> {
        for ch in chars {
            let label = scalar_label::<ALIAS>(labels, ch);
            if ALIAS && label == PROJECT {
                return ControlFlow::Break(ch.len_utf8());
            }
            if label == 0 {
                state = 0;
                continue;
            }
            state = self.cells[(state + u32::from(label)) as usize];
            if (state as i32) < 0 {
                return ControlFlow::Continue(Some(&self.reports[!state as usize]));
            }
        }
        ControlFlow::Continue(None)
    }

    // One accepting report supplies both a witness and the first
    // candidate for a leftmost search. Neither needs suffix delivery.
    #[inline]
    fn first<const S: bool>(&self, trie: &Trie<S>, text: &str) -> Option<(&Report, usize)> {
        self.walk::<false, _>(&trie.labels, text, |report, end| {
            ControlFlow::Break((report.expect("ordinary input never projects"), end))
        })
        .break_value()
    }
}

struct Edge {
    label: u32,
    first: usize,
    end: usize,
    depth: usize,
}

struct Placement {
    free: Vec<u64>,
    cursor: [usize; 32],
    width: usize,
}

impl Placement {
    fn place(&mut self, nodes: &mut Vec<Node>, edges: &[Edge]) -> Option<u32> {
        // Rows with similar fanout compete for the same gaps. Keep a
        // separate cursor for each size class so singleton rows fill holes
        // skipped by wide rows. A check stores the parent, so bases may repeat.
        let cursor = &mut self.cursor[edges.len().ilog2() as usize];
        loop {
            if *cursor == self.free.len() {
                let len = nodes.len().checked_add(self.width)?;
                u32::try_from(len).ok()?;
                nodes.try_reserve(self.width).ok()?;
                nodes.resize(len, VACANT);
                self.free.resize(len / 64, u64::MAX);
            }
            let mut available = self.free[*cursor];
            while available != 0 {
                let anchor = *cursor as u32 * 64 + available.trailing_zeros();
                let base = anchor ^ edges[0].label;
                // The alphabet fits in the low bits of a power-of-two
                // block, so every XOR stays inside the anchor's block.
                if edges[1..]
                    .iter()
                    .all(|e| nodes[(base ^ e.label) as usize].parent == NONE)
                {
                    return Some(base);
                }
                available &= available - 1;
            }
            *cursor += 1;
        }
    }
}

impl<const SCALAR: bool> Trie<SCALAR> {
    fn symbol(word: &str, depth: usize) -> (usize, usize) {
        if SCALAR {
            let ch = word[depth..].chars().next().unwrap();
            (ch as usize, depth + ch.len_utf8())
        } else {
            (word.as_bytes()[depth] as usize, depth + 1)
        }
    }

    pub(super) fn build(words: &[&str]) -> Option<Self> {
        if words.is_empty() || words.len() >= NONE as usize {
            return None;
        }
        let mut order: Vec<_> = (0..words.len()).collect();
        if !words.is_sorted() {
            order.sort_unstable_by_key(|&id| (words[id], id));
        }
        let mut labels = vec![0u16; if SCALAR { 65536 } else { 256 }];
        let mut alphabet = 0u32;
        // Number initials first in lexical order. Root edges then occupy
        // exactly 1..=initials and a failed transition needs no root lookup.
        for &id in &order {
            let word = words[id];
            if word.is_empty() || word.len() > u32::MAX as usize {
                return None;
            }
            let entry = labels.get_mut(Self::symbol(word, 0).0)?;
            if *entry == 0 {
                alphabet += 1;
                *entry = u16::try_from(alphabet).ok()?;
            }
        }
        let initials = alphabet;
        for word in words {
            let mut i = 0;
            while i < word.len() {
                let (c, end) = Self::symbol(word, i);
                let entry = labels.get_mut(c)?;
                if *entry == 0 {
                    alphabet += 1;
                    *entry = u16::try_from(alphabet).ok()?;
                }
                i = end;
            }
        }
        let width = (alphabet as usize + 1).next_power_of_two().max(64);
        let mut place = Placement {
            free: vec![u64::MAX; width / 64],
            cursor: [0; 32],
            width,
        };
        place.free[0] &= !1;
        let mut trie = Self {
            labels,
            initials,
            dense: None,
            nodes: vec![VACANT; width],
            depths: vec![0; width],
            patterns: words
                .iter()
                .map(|s| Pattern {
                    len: s.len() as u32,
                    next: NONE,
                })
                .collect(),
        };
        trie.nodes[0].parent = 0;
        // Breadth-first placement needs only the live prefix intervals.
        // Failure links refer to shallower rows already stored in the trie.
        let mut queue = VecDeque::from([(0, words.len(), 0, 0u32)]);
        let mut edges = Vec::new();
        while let Some((mut i, end, depth, parent)) = queue.pop_front() {
            edges.clear();
            while i < end {
                let first = i;
                let word = words[order[i]];
                let (c, d) = Self::symbol(word, depth);
                let key = &word.as_bytes()[depth..d];
                i += 1;
                while i < end && words[order[i]].as_bytes().get(depth..d) == Some(key) {
                    i += 1;
                }
                edges.push(Edge {
                    label: trie.labels[c] as u32,
                    first,
                    end: i,
                    depth: d,
                });
            }
            let base = place.place(&mut trie.nodes, &edges)?;
            trie.depths.resize(trie.nodes.len(), 0);
            trie.nodes[parent as usize].base = base;
            for edge in &edges {
                let id = base ^ edge.label;
                debug_assert!(parent != 0 || id == edge.label);
                place.free[id as usize / 64] &= !(1 << (id % 64));
                let fail = if parent == 0 {
                    0
                } else {
                    trie.step(trie.nodes[parent as usize].fail, edge.label)
                };
                let mut output = trie.nodes[fail as usize].output;
                let mut first = edge.first;
                while first < edge.end && words[order[first]].len() == edge.depth {
                    first += 1
                }
                for &pattern in order[edge.first..first].iter().rev() {
                    trie.patterns[pattern].next = output;
                    output = pattern as u32;
                }
                trie.nodes[id as usize] = Node {
                    parent,
                    base: NONE,
                    fail,
                    output,
                };
                trie.depths[id as usize] = edge.depth as u32;
                if first < edge.end {
                    queue.push_back((first, edge.end, edge.depth, id));
                }
            }
        }
        if SCALAR {
            trie.dense = Rows::build(&trie, alphabet as usize + 1);
        }
        Some(trie)
    }

    #[inline(always)]
    fn step(&self, mut state: u32, label: u32) -> u32 {
        if label == 0 {
            return 0;
        }
        while state != 0 {
            let node = self.nodes[state as usize];
            if node.base != NONE {
                let child = node.base ^ label;
                if self.nodes[child as usize].parent == state {
                    return child;
                }
            }
            state = node.fail;
        }
        if label <= self.initials { label } else { 0 }
    }

    #[inline(always)]
    fn walk<B>(
        &self,
        text: &str,
        visit: impl FnMut(Prefix, u32, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.walk_labels::<false, B>(&self.labels, text, visit)
    }

    #[inline(always)]
    fn walk_labels<const ALIAS: bool, B>(
        &self,
        labels: &[u16],
        text: &str,
        mut visit: impl FnMut(Prefix, u32, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if SCALAR && let Some(rows) = &self.dense {
            return rows.walk::<ALIAS, B>(labels, text, |report, end| match report {
                Some(r) => visit(r.prefix, r.output, end),
                None => visit(Prefix::Project, NONE, end),
            });
        }
        let mut state = 0;
        let mut node = self.nodes[0];
        // Keep the current row across symbols. Only reload it on a real
        // transition or when a non-root failure needs another probe.
        // Match the dense scanner's callback contract. Only real
        // outputs and projection barriers reach the visitor.
        let mut report = |prefix, output, end| {
            if output == NONE && !matches!(prefix, Prefix::Project) {
                return ControlFlow::Continue(());
            }
            visit(prefix, output, end)
        };
        let mut advance = |label: u32, end| {
            if ALIAS && label == u32::from(PROJECT) {
                return report(Prefix::Project, NONE, text.floor_char_boundary(end - 1));
            }
            if label == 0 {
                state = 0;
                return ControlFlow::Continue(());
            }
            let target = if label <= self.initials { label } else { 0 };
            while state != 0 {
                if node.base != NONE {
                    let child = node.base ^ label;
                    let next = self.nodes[child as usize];
                    if next.parent == state {
                        state = child;
                        node = next;
                        return report(Prefix::Live(state), node.output, end);
                    }
                }
                state = node.fail;
                if state == 0 {
                    break;
                }
                node = self.nodes[state as usize];
            }
            state = target;
            node = self.nodes[state as usize];
            report(Prefix::Live(state), node.output, end)
        };
        let bytes = text.as_bytes();
        if SCALAR {
            let mut chars = text.chars();
            while let Some(ch) = chars.next() {
                let label = scalar_label::<ALIAS>(labels, ch);
                advance(u32::from(label), text.len() - chars.as_str().len())?;
            }
        } else {
            for (i, &b) in bytes.iter().enumerate() {
                advance(labels[b as usize] as u32, i + 1)?;
            }
        }
        ControlFlow::Continue(())
    }

    #[inline]
    pub(super) fn first(&self, text: &str) -> Option<usize> {
        if SCALAR && let Some(rows) = &self.dense {
            return rows.first(self, text).map(|(r, _)| r.output as usize);
        }
        self.walk(text, |_, out, _| ControlFlow::Break(out as usize))
            .break_value()
    }

    pub(super) fn earliest(&self, text: &str) -> Option<Hit> {
        self.earliest_labels::<false>(&self.labels, text)
            .expect("ordinary input never projects")
    }

    // The outer option distinguishes a required projection from a final miss.
    fn earliest_labels<const ALIAS: bool>(
        &self,
        labels: &[u16],
        text: &str,
    ) -> Option<Option<Hit>> {
        let first = self.walk_labels::<ALIAS, _>(labels, text, |s, out, end| {
            ControlFlow::Break((s, out, end))
        });
        let ControlFlow::Break((prefix, out, mut end)) = first else {
            return Some(None);
        };
        let mut state = match prefix {
            Prefix::Terminal(len) => {
                return Some(Some(Hit::new(end - len as usize, end, out as usize)));
            }
            Prefix::Live(state) => state,
            Prefix::Project => return None,
        };
        let hit = |id: u32, end| {
            Hit::new(
                end - self.patterns[id as usize].len as usize,
                end,
                id as usize,
            )
        };
        let mut best = hit(out, end);
        // Only a still-live prefix that began earlier can beat this hit.
        while end < text.len() && end - best.start < (self.depths[state as usize] as usize) {
            let (c, next) = Self::symbol(text, end);
            let label = if ALIAS {
                let label = scalar_label::<true>(labels, char::from_u32(c as u32).unwrap());
                if label == PROJECT {
                    return None;
                }
                label
            } else {
                labels.get(c).copied().unwrap_or(0)
            };
            state = self.step(state, u32::from(label));
            end = next;
            let out = self.nodes[state as usize].output;
            if out != NONE {
                let candidate = hit(out, end);
                if candidate.start < best.start {
                    best = candidate;
                }
            }
        }
        Some(Some(best))
    }

    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.walk(text, |_, mut out, end| {
            while out != NONE {
                let p = &self.patterns[out as usize];
                hit(out as usize, end - p.len as usize..end)?;
                out = p.next;
            }
            ControlFlow::Continue(())
        })
    }
}

// Fold the scalar transform into the input alphabet. Symbols absent
// from every spelling reset the automaton, even when their replacement
// contains several scalars. Each nonzero transition preserves the input
// width, so an entire matching run uses source offsets directly.
pub(crate) enum Normalized {
    Remapped(Trie<true>),
    // Keys already indexed by an ordinary scalar trie can share its
    // transitions, suffix chains and pattern ordinals.
    Stable(Box<[u16]>),
}

const PROJECT: u16 = u16::MAX;

impl Normalized {
    pub(crate) fn preferred(text: &str) -> bool {
        text.len() < super::MIN_BLOCK_BYTES && Self::preferred_prefix(text)
    }

    pub(crate) fn preferred_prefix(text: &str) -> bool {
        // Early answers can finish before a full block is needed.
        const PREFIX: usize = 64;
        !text.as_bytes()[..text.len().min(PREFIX)].is_ascii()
    }

    pub(crate) fn build(words: &[&str]) -> Option<Box<Self>> {
        Self::with_labels(words, true)
    }

    pub(crate) fn build_stable(words: &[&str]) -> Option<Box<Self>> {
        Self::with_labels(words, false)
    }

    fn with_labels(words: &[&str], remap: bool) -> Option<Box<Self>> {
        let mut trie = Trie::<true>::build(words)?;
        trie.labels = Self::labels(&trie.labels, remap)?;
        Some(Box::new(Self::Remapped(trie)))
    }

    pub(crate) fn shared(index: &super::Index, remap: bool) -> Option<Box<Self>> {
        let super::Index::Charwise(scalar) = index else {
            return None;
        };
        let labels = Self::labels(&scalar.index.labels, remap)?;
        Some(Box::new(Self::Stable(labels.into_boxed_slice())))
    }

    fn labels(labels: &[u16], remap: bool) -> Option<Vec<u16>> {
        if labels.contains(&PROJECT) {
            return None;
        }
        let mut result = labels.to_vec();
        // Keys arrive in scalar order. Supplementary keys are handled
        // by the shared change mask instead of growing every dictionary.
        for (ch, out) in crate::views::normalization_keys() {
            let Some(slot) = result.get_mut(ch as usize) else {
                break;
            };
            let label = |c: char| labels.get(c as usize).copied().unwrap_or(0);
            *slot = if !out.is_empty() && out.chars().all(|c| label(c) == 0) {
                0
            } else if remap && out.len() == ch.len_utf8() && out.chars().count() == 1 {
                label(out.chars().next().unwrap())
            } else {
                PROJECT
            };
        }
        Some(result)
    }

    fn parts<'a>(&'a self, index: &'a super::Index) -> (&'a Trie<true>, &'a [u16]) {
        match self {
            Self::Remapped(trie) => (trie, trie.labels.as_slice()),
            Self::Stable(labels) => {
                let super::Index::Charwise(scalar) = index else {
                    unreachable!("stable labels borrow their scalar trie")
                };
                (&scalar.index, labels.as_ref())
            }
        }
    }

    pub(crate) fn skip(&self, index: &super::Index, starts: &super::Impact, text: &str) -> usize {
        let (trie, labels) = self.parts(index);
        starts.skip(text, |suffix| {
            let mut chars = suffix.chars();
            let label = scalar_label::<true>(labels, chars.next().unwrap());
            // Root edges are numbered 1..=initials. A longer word needs
            // another participating scalar immediately after this one.
            label == PROJECT
                || (label != 0
                    && u32::from(label) <= trie.initials
                    && (trie.nodes[label as usize].output != NONE
                        || chars
                            .next()
                            .is_some_and(|c| scalar_label::<true>(labels, c) != 0)))
        })
    }

    pub(crate) fn earliest(&self, index: &super::Index, text: &str) -> Option<Option<Hit>> {
        let (trie, labels) = self.parts(index);
        trie.earliest_labels::<true>(labels, text)
    }

    // A witness can stop immediately. Otherwise return the source
    // offset of the first scalar requiring projection, if any.
    pub(crate) fn scan<B>(
        &self,
        index: &super::Index,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B, Option<usize>> {
        let result = self.scan_until(index, text, Err, |id, span| hit(id, span).map_break(Ok));
        match result {
            ControlFlow::Continue(()) => ControlFlow::Continue(None),
            ControlFlow::Break(Err(cut)) => ControlFlow::Continue(Some(cut)),
            ControlFlow::Break(Ok(x)) => ControlFlow::Break(x),
        }
    }

    // A caller that retries the whole view can discard the projection
    // offset and use the same exit type as an ordinary proof.
    #[inline]
    pub(crate) fn scan_until<B>(
        &self,
        index: &super::Index,
        text: &str,
        project: impl Fn(usize) -> B,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let (trie, labels) = self.parts(index);
        trie.walk_labels::<true, _>(labels, text, |state, mut out, end| {
            if matches!(state, Prefix::Project) {
                return ControlFlow::Break(project(end));
            }
            while out != NONE {
                let p = &trie.patterns[out as usize];
                hit(out as usize, end - p.len as usize..end)?;
                out = p.next;
            }
            ControlFlow::Continue(())
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/xor.rs"]
mod tests;
