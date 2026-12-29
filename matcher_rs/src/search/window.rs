//! Probe overlapping four-byte windows without a serial DFA dependency.
//! Each literal has one fixed anchor, so its first verified anchor gives its
//! earliest occurrence. Different literals may have different anchor offsets.

use super::{Hit, Index, Patterns, Start};

mod pairs;

const ROWS: usize = 1 << 13;
const LANES: usize = 8;

pub(crate) struct Windows {
    rows: Box<[Row; ROWS]>,
    pairs: Option<Box<pairs::Masks>>,
    entries: Box<[Entry]>,
    max_offset: usize,
}

#[derive(Clone, Copy, Default)]
struct Row {
    mask: u32,
    start: u16,
    len: u16,
}

#[derive(Clone, Copy, Default)]
struct Entry {
    edges: [u32; 2],
    bytes: u32,
    pattern: u16,
    offset: u8,
    len: u8,
}

// Together the two ends cover every byte of a 4..=8 byte literal.
fn edges(bytes: &[u8]) -> [u32; 2] {
    [load(bytes), load(&bytes[bytes.len() - 4..])]
}

fn load(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap())
}

// Shifting the multiplier by a byte drops the fourth byte of the window.
// The first three bytes select a row. The fourth selects a bit within it.
fn row(x: u32) -> usize {
    (x.wrapping_mul(0x9e37_79b9 << 8) >> (32 - ROWS.ilog2())) as usize
}

fn bit(x: u32) -> u32 {
    1 << ((x >> 24) & 31)
}

impl Entry {
    #[inline(always)]
    fn verify(&self, patterns: Patterns<'_>, bytes: &[u8], pos: usize, x: u32) -> Option<Hit> {
        let id = self.pattern as usize;
        let len = self.len as usize;
        let start = pos.checked_sub(self.offset as usize)?;
        if len == 3 {
            if x & 0xff_ffff != self.bytes {
                return None;
            }
        } else if x != self.bytes
            || len > bytes.len() - start
            || (len > 4 && edges(&bytes[start..start + len]) != self.edges)
            || (len > 8
                && !bytes[start..].starts_with(&patterns.text.as_bytes()[patterns.range(id)]))
        {
            return None;
        }
        Some(Hit::new(start, start + len, id))
    }
}

impl Windows {
    pub(crate) fn build(words: &[&str], index: Option<&Index>) -> Option<Self> {
        // Dictionaries without an ASCII word compete with a cheap start
        // test. Require vector anchors for these, selective byte searches
        // and single-word ID bitmaps. Keep the usual density checks.
        let vector = pairs::backend(words.len());
        let scalar = words.len() > 64
            && index.is_none_or(|idx| matches!(idx.unfiltered_dfa(), Some((_, Start::Any))))
            && words.iter().any(|word| word.is_ascii());
        if (!scalar && vector.is_none())
            || words.len() > u16::MAX as usize
            || !words.iter().all(|w| (3..=64).contains(&w.len()))
        {
            return None;
        }
        // A shared UTF-8 lead can consume half of a four-byte anchor.
        // Limit the number of words per table row in that case.
        if !scalar
            && let Some(backend) = vector
            && words.len() > backend.rows()
            && !words[0].as_bytes()[0].is_ascii()
            && words
                .iter()
                .all(|word| word.as_bytes()[0] == words[0].as_bytes()[0])
        {
            return None;
        }
        let mut freq = vec![0u32; ROWS];
        for word in words {
            for x in word.as_bytes().windows(4).map(load) {
                freq[row(x)] += 1;
                freq[row(x >> 8)] += 1;
            }
        }
        let mut rows: Box<[Row; ROWS]> = vec![Row::default(); ROWS]
            .into_boxed_slice()
            .try_into()
            .ok()?;
        let mut entries = Vec::with_capacity(words.len());
        let mut max_offset = 0;
        for (pattern, word) in words.iter().enumerate() {
            let bytes = word.as_bytes();
            // Minimize estimated probe frequency times verification work.
            let (offset, x) = bytes
                .windows(4)
                .map(load)
                .enumerate()
                .min_by_key(|&(_, x)| {
                    let k = row(x);
                    u64::from(freq[k] + freq[row(x >> 8)]) * (1 + u64::from(rows[k].len))
                })
                .unwrap_or_else(|| (0, load_three(bytes)));
            max_offset = max_offset.max(offset);
            let k = row(x);
            rows[k].mask |= if bytes.len() == 3 { u32::MAX } else { bit(x) };
            rows[k].len += 1;
            entries.push(Entry {
                edges: if bytes.len() > 4 {
                    edges(bytes)
                } else {
                    [0; 2]
                },
                bytes: x,
                pattern: pattern as u16,
                offset: offset as u8,
                len: bytes.len() as u8,
            });
        }
        let pairs = vector.and_then(|backend| pairs::build(&entries, backend));
        let mut index = Self {
            pairs,
            rows,
            entries: entries.into_boxed_slice(),
            max_offset,
        };
        if !scalar && !index.vectorized() {
            return None;
        }
        // Use the dictionary as a sample. Discount each term's own anchor
        // and reject more than one extra verification per group of probes.
        let mut checks = 0usize;
        let mut total = 0;
        for word in words {
            total += word.len();
            let bytes = word.as_bytes();
            for x in bytes
                .windows(4)
                .map(load)
                .chain((bytes.len() == 3).then(|| load_three(bytes)))
            {
                if index.candidate(x) {
                    checks = checks.saturating_add(index.rows[row(x)].len as usize);
                }
            }
        }
        if checks - words.len() > total / LANES {
            return None;
        }
        // Claim a contiguous bucket on first use and fill it backwards.
        // Only the very last insertion in the first bucket can return
        // its cursor to zero, when no entries for that bucket remain.
        let mut end = 0;
        let mut ordered = vec![Entry::default(); words.len()];
        for entry in &index.entries {
            let r = &mut index.rows[row(entry.bytes)];
            if r.start == 0 {
                end += r.len;
                r.start = end;
            }
            r.start -= 1;
            ordered[usize::from(r.start)] = *entry;
        }
        index.entries = ordered.into_boxed_slice();
        Some(index)
    }

    // Keep the scalar scan for small inputs with an immediate candidate.
    // The first probe only chooses a scanner. Both start at byte zero.
    #[inline]
    fn use_vector(&self, backend: super::simd::Backend, bytes: &[u8]) -> bool {
        bytes.len() >= 64
            || (bytes.len() >= 32 && backend.masked_loads() && !self.candidate(load(bytes)))
    }

    // Use the single-row scanner only when it would vectorize. A clear
    // prefix of up to 32 starts favors it over interleaved DFA lanes.
    pub(crate) fn prefer_row(&self, text: &str) -> bool {
        let bytes = text.as_bytes();
        self.pairs.as_ref().is_some_and(|pairs| {
            self.use_vector(pairs.backend, bytes)
                && self.clear_vector_blocks(&bytes[..bytes.len().min(32 + 3)])
        })
    }

    // A scalar tail may still match after the vector probes.
    pub(crate) fn clear_vector_blocks(&self, bytes: &[u8]) -> bool {
        self.pairs.as_ref().is_some_and(|p| {
            p.backend
                .scan(&p.tables, bytes, |_, _| std::ops::ControlFlow::Break(()))
                .is_continue()
        })
    }

    pub(crate) fn vectorized(&self) -> bool {
        self.pairs.is_some()
    }

    #[inline]
    fn bucket(&self, x: u32) -> &[Entry] {
        let r = self.rows[row(x)];
        let start = usize::from(r.start);
        &self.entries[start..start + usize::from(r.len)]
    }

    #[inline(always)]
    fn candidate(&self, x: u32) -> bool {
        self.rows[row(x)].mask & bit(x) != 0
    }

    // Err(base) requests a suffix scan. No unchecked anchor can start a
    // match before pos - max_offset, rounded up to a UTF-8 boundary.
    pub(crate) fn scan(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        emit: impl FnMut(Hit) -> usize,
    ) -> Result<(), usize> {
        self.bounded(patterns, text, false, emit)
    }

    fn bounded(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        witness: bool,
        mut emit: impl FnMut(Hit) -> usize,
    ) -> Result<(), usize> {
        let bytes = text.as_bytes();
        // Each bucket entry spends one group of probes. Idle stretches
        // clear the debt but cannot bank credit for a later dense run.
        let mut paid_until = 0;
        let mut verify = |pos: usize, x: u32, limit: &mut usize| {
            let bucket = self.bucket(x);
            paid_until = paid_until.max(pos) + LANES * bucket.len();
            if paid_until > pos + LANES * LANES {
                return Err(text.ceil_char_boundary(pos.saturating_sub(self.max_offset)));
            }
            for e in bucket {
                if let Some(hit) = e.verify(patterns, bytes, pos, x) {
                    *limit = emit(hit);
                }
            }
            Ok(())
        };
        let mut pos = 0;
        let mut limit = usize::MAX;
        // Witnesses have already tried the vector path in any().
        if !witness
            && let Some(pairs) = &self.pairs
            && self.use_vector(pairs.backend, bytes)
        {
            use std::ops::ControlFlow;
            const STEP: usize = 12;
            let slack = 8 * STEP;
            let mut until = 0usize;
            pos = match pairs.backend.scan(&pairs.tables, bytes, |at, _| {
                until = until.max(at) + STEP;
                if until > at + slack {
                    return ControlFlow::Break(Err(
                        text.ceil_char_boundary(at.saturating_sub(self.max_offset))
                    ));
                }
                let x = load(&bytes[at..]);
                if self.candidate(x)
                    && let Err(base) = verify(at, x, &mut limit)
                {
                    return ControlFlow::Break(Err(base));
                }
                // Only a bounded scalar suffix can improve a verified first hit.
                if limit != usize::MAX {
                    return ControlFlow::Break(Ok(at + 1));
                }
                ControlFlow::Continue(())
            }) {
                ControlFlow::Continue(tail) => tail,
                ControlFlow::Break(result) => result?,
            };
        }
        while pos <= limit && pos + LANES + 3 <= bytes.len() {
            let block = &bytes[pos..pos + LANES + 3];
            for lane in 0..LANES {
                let x = load(&block[lane..]);
                if self.candidate(x) {
                    if pos + lane > limit {
                        return Ok(());
                    }
                    verify(pos + lane, x, &mut limit)?;
                }
            }
            pos += LANES;
            if pos > limit {
                return Ok(());
            }
        }
        while pos <= limit && pos + 4 <= bytes.len() {
            let x = load(&bytes[pos..]);
            if self.candidate(x) {
                verify(pos, x, &mut limit)?;
            }
            pos += 1;
        }
        if pos <= limit && pos + 3 == bytes.len() {
            let x = load_three(&bytes[pos..]);
            if self.candidate(x) {
                verify(pos, x, &mut limit)?;
            }
        }
        Ok(())
    }

    // A witness may be returned as soon as its anchor is verified.
    // Charge each bucket entry one check and each empty bucket one
    // lookup. On a burst, leave the unverified anchor and all possible
    // starts containing it for the fallback scanner.
    #[inline(never)]
    pub(crate) fn any(&self, patterns: Patterns<'_>, text: &str) -> Result<Option<usize>, usize> {
        use std::ops::ControlFlow;
        const STEP: usize = 12;
        let bytes = text.as_bytes();
        if let Some(pairs) = &self.pairs
            && self.use_vector(pairs.backend, bytes)
        {
            // Settle a probable immediate match without the vector setup.
            if bytes.len() >= 64 {
                let x = load(bytes);
                if self.candidate(x) {
                    for entry in self.bucket(x).iter().take(2) {
                        if let Some(hit) = entry.verify(patterns, bytes, 0, x) {
                            return Ok(Some(hit.pattern));
                        }
                    }
                }
            }
            let mut until = 0;
            let scan = pairs.backend.scan(&pairs.tables, bytes, |pos, _| {
                let x = load(&bytes[pos..]);
                let bucket = self.bucket(x);
                until = until.max(pos) + STEP * bucket.len().max(1);
                if until > pos + 2 * STEP {
                    return ControlFlow::Break(Err(
                        text.ceil_char_boundary(pos.saturating_sub(self.max_offset))
                    ));
                }
                for e in bucket {
                    if let Some(hit) = e.verify(patterns, bytes, pos, x) {
                        return ControlFlow::Break(Ok(Some(hit.pattern)));
                    }
                }
                ControlFlow::Continue(())
            });
            match scan {
                ControlFlow::Break(result) => return result,
                ControlFlow::Continue(pos) => {
                    // The vector scan covers every four-byte anchor.
                    // Only the final triple is outstanding.
                    debug_assert_eq!(pos + 3, bytes.len());
                    let x = load_three(&bytes[pos..]);
                    return Ok(self
                        .bucket(x)
                        .iter()
                        .find(|e| e.len == 3 && x == e.bytes)
                        .map(|e| e.pattern as usize));
                }
            }
        }
        self.first(patterns, text, true)
            .map(|hit| hit.map(|h| h.pattern))
    }

    // A competing anchor must be at or before best.start + max_offset.
    // Thus a fallback still includes the current best in its suffix.
    pub(crate) fn first(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        any: bool,
    ) -> Result<Option<Hit>, usize> {
        let mut best: Option<Hit> = None;
        let key = |h: Hit| (h.start, h.end, h.pattern);
        self.bounded(patterns, text, any, |hit| {
            let current = best.get_or_insert(hit);
            if key(hit) < key(*current) {
                *current = hit;
            }
            if any {
                0
            } else if current.start == 0 {
                // Only a shorter prefix can win, and its anchor must
                // fit inside the current match.
                self.max_offset.min(current.end - 3)
            } else {
                current.start + self.max_offset
            }
        })?;
        Ok(best)
    }
}

fn load_three(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0])
}

impl Index {
    // Keep a selective prefix search when its first candidate is distant.
    // A nearby prefix may repeat often enough to favor independent anchors.
    pub(crate) fn prefer_windows(&self, text: &str, race_lanes: bool) -> bool {
        let Some((dfa, start)) = self.dense_index() else {
            return false;
        };
        // Let the DFA skip long ASCII prefixes in whole blocks.
        if matches!(start, Start::NonAscii) && !super::start::non_ascii_near_start(text) {
            return false;
        }
        if !dfa.filtered() {
            return !race_lanes;
        }
        let sample = &text[..text.floor_char_boundary(256.min(text.len()))];
        start.offset(sample).is_some() && dfa.candidate(sample.as_bytes()).is_some()
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/window.rs"]
mod tests;
