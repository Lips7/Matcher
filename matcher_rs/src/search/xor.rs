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
    nodes: Vec<Node>,
    depths: Vec<u32>,
    patterns: Vec<Pattern>,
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
    fn walk<const ALIAS: bool, B>(
        &self,
        text: &str,
        mut visit: impl FnMut(u32, u32, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut state = 0;
        let mut node = self.nodes[0];
        // Keep the current row across symbols. Only reload it on a real
        // transition or when a non-root failure needs another probe.
        let mut advance = |label: u32, end| {
            if ALIAS && label == u32::from(PROJECT) {
                // NONE is never a live state. The normalized visitor
                // stops here before this sentinel can reach the trie.
                return visit(NONE, NONE, text.floor_char_boundary(end - 1));
            }
            if label == 0 {
                state = 0;
                return visit(0, NONE, end);
            }
            let target = if label <= self.initials { label } else { 0 };
            while state != 0 {
                if node.base != NONE {
                    let child = node.base ^ label;
                    let next = self.nodes[child as usize];
                    if next.parent == state {
                        state = child;
                        node = next;
                        return visit(state, node.output, end);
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
            visit(state, node.output, end)
        };
        let bytes = text.as_bytes();
        if SCALAR {
            let mut pos = 0;
            while pos < bytes.len() {
                let b = bytes[pos];
                // Every iteration starts at a UTF-8 boundary. Only BMP scalars
                // have labels. A mapped supplementary input may still
                // contribute a BMP symbol and needs the full projection.
                let k = if b < 128 {
                    pos += 1;
                    b as usize
                } else if b < 224 {
                    let k = ((b as usize & 31) << 6) | (bytes[pos + 1] as usize & 63);
                    pos += 2;
                    k
                } else if b < 240 {
                    let k = ((b as usize & 15) << 12)
                        | ((bytes[pos + 1] as usize & 63) << 6)
                        | (bytes[pos + 2] as usize & 63);
                    pos += 3;
                    k
                } else {
                    pos += 4;
                    let mapped = ALIAS
                        && crate::views::normalized_scalar(text[pos - 4..].chars().next().unwrap())
                            .is_some();
                    advance(if mapped { u32::from(PROJECT) } else { 0 }, pos)?;
                    continue;
                };
                advance(self.labels[k] as u32, pos)?;
            }
        } else {
            for (i, &b) in bytes.iter().enumerate() {
                advance(self.labels[b as usize] as u32, i + 1)?;
            }
        }
        ControlFlow::Continue(())
    }

    #[inline]
    pub(super) fn first(&self, text: &str) -> Option<usize> {
        self.walk::<false, _>(text, |_, out, _| {
            if out == NONE {
                ControlFlow::Continue(())
            } else {
                ControlFlow::Break(out as usize)
            }
        })
        .break_value()
    }

    pub(super) fn earliest(&self, text: &str) -> Option<Hit> {
        let (mut state, out, mut end) = self
            .walk::<false, _>(text, |s, out, end| {
                if out == NONE {
                    ControlFlow::Continue(())
                } else {
                    ControlFlow::Break((s, out, end))
                }
            })
            .break_value()?;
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
            state = self.step(state, self.labels.get(c).copied().unwrap_or(0) as u32);
            end = next;
            let out = self.nodes[state as usize].output;
            if out != NONE {
                let candidate = hit(out, end);
                if candidate.start < best.start {
                    best = candidate;
                }
            }
        }
        Some(best)
    }

    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.walk::<false, _>(text, |_, mut out, end| {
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
pub(crate) struct Normalized(Trie<true>);

const PROJECT: u16 = u16::MAX;

impl Normalized {
    pub(crate) fn build(words: &[&str]) -> Option<Box<Self>> {
        let mut trie = Trie::<true>::build(words)?;
        if trie.labels.contains(&PROJECT) {
            return None;
        }
        let labels = trie.labels.clone();
        for (code, slot) in trie.labels.iter_mut().enumerate() {
            let Some(ch) = char::from_u32(code as u32) else {
                continue;
            };
            let Some(out) = crate::views::normalized_scalar(ch) else {
                continue;
            };
            let label = |c: char| labels.get(c as usize).copied().unwrap_or(0);
            *slot = if !out.is_empty() && out.chars().all(|c| label(c) == 0) {
                0
            } else if out.len() == ch.len_utf8() && out.chars().count() == 1 {
                label(out.chars().next().unwrap())
            } else {
                PROJECT
            };
        }
        Some(Box::new(Self(trie)))
    }

    // A witness can stop immediately. Otherwise return the source
    // offset of the first scalar requiring projection, if any.
    pub(crate) fn scan(
        &self,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<usize>,
    ) -> ControlFlow<usize, Option<usize>> {
        let result = self.0.walk::<true, _>(text, |state, mut out, end| {
            if state == NONE {
                return ControlFlow::Break(Err(end));
            }
            while out != NONE {
                let p = &self.0.patterns[out as usize];
                hit(out as usize, end - p.len as usize..end).map_break(Ok)?;
                out = p.next;
            }
            ControlFlow::Continue(())
        });
        match result {
            ControlFlow::Continue(()) => ControlFlow::Continue(None),
            ControlFlow::Break(Err(cut)) => ControlFlow::Continue(Some(cut)),
            ControlFlow::Break(Ok(x)) => ControlFlow::Break(x),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/xor.rs"]
mod tests;
