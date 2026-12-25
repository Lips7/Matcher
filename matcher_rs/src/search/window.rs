//! Probe eight overlapping four-byte windows without a serial DFA dependency.
//! Each literal has one fixed anchor, so its first verified anchor gives its
//! earliest occurrence. Different literals may have different anchor offsets.

use super::{Hit, Patterns};

const ROWS: usize = 1 << 15;
const LANES: usize = 8;

pub(crate) struct Windows {
    masks: Box<[u32; ROWS]>,
    starts: Box<[u16]>,
    entries: Box<[Entry]>,
    max_offset: usize,
}

struct Entry {
    bytes: u32,
    pattern: u16,
    offset: u8,
    len: u8,
}

fn load(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap())
}

// The first three bytes select a row. The fourth selects a bit within it.
fn row(x: u32) -> usize {
    ((x & 0xff_ffff).wrapping_mul(0x9e37_79b9) >> 17) as usize
}

fn bit(x: u32) -> u32 {
    1 << ((x >> 24) & 31)
}

impl Windows {
    pub(crate) fn build(words: &[&str]) -> Option<Self> {
        // Leave small dictionaries to the single-word ID bitmap. Bound the
        // cost of exact checks and keep every posting in eight bytes.
        if !(65..=u16::MAX as usize).contains(&words.len())
            || !words.iter().any(|word| word.is_ascii())
            || !words.iter().all(|w| (3..=64).contains(&w.len()))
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
        let mut masks: Box<[u32; ROWS]> = vec![0u32; ROWS].into_boxed_slice().try_into().ok()?;
        let mut starts = vec![0u16; ROWS + 1].into_boxed_slice();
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
                    u64::from(freq[k] + freq[row(x >> 8)]) * (1 + u64::from(starts[k + 1]))
                })
                .unwrap_or_else(|| (0, load_three(bytes)));
            max_offset = max_offset.max(offset);
            let k = row(x);
            masks[k] |= if bytes.len() == 3 { u32::MAX } else { bit(x) };
            starts[k + 1] += 1;
            entries.push(Entry {
                bytes: x,
                pattern: pattern as u16,
                offset: offset as u8,
                len: bytes.len() as u8,
            });
        }
        for i in 1..=ROWS {
            starts[i] += starts[i - 1];
        }
        let mut index = Self {
            masks,
            starts,
            entries: entries.into_boxed_slice(),
            max_offset,
        };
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
                    checks = checks.saturating_add(index.bucket(x).len());
                }
            }
        }
        if checks - words.len() > total / LANES {
            return None;
        }
        index.entries.sort_unstable_by_key(|e| row(e.bytes));
        Some(index)
    }

    #[inline]
    fn bucket(&self, x: u32) -> &[Entry] {
        let k = row(x);
        &self.entries[self.starts[k] as usize..self.starts[k + 1] as usize]
    }

    #[inline(always)]
    fn candidate(&self, x: u32) -> bool {
        self.masks[row(x)] & bit(x) != 0
    }

    // Each callback gives the last anchor that could still affect the
    // result. On excessive fanout return false to replay the original index.
    pub(crate) fn scan(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        mut emit: impl FnMut(Hit) -> usize,
    ) -> bool {
        let bytes = text.as_bytes();
        let mut checks = 0;
        let mut verify = |pos: usize, x: u32, limit: &mut usize| {
            let bucket = self.bucket(x);
            checks += bucket.len();
            if checks > LANES + pos / LANES {
                return false;
            }
            for e in bucket {
                let id = e.pattern as usize;
                let len = e.len as usize;
                let Some(start) = pos.checked_sub(e.offset as usize) else {
                    continue;
                };
                if len == 3 {
                    if x & 0xff_ffff != e.bytes {
                        continue;
                    }
                } else if x != e.bytes
                    || len > bytes.len() - start
                    || (len > 4
                        && !bytes[start..]
                            .starts_with(&patterns.text.as_bytes()[patterns.range(id)]))
                {
                    continue;
                }
                *limit = emit(Hit::new(start, start + len, id));
            }
            true
        };
        let mut pos = 0;
        let mut limit = usize::MAX;
        while pos + LANES + 3 <= bytes.len() {
            let block = &bytes[pos..pos + LANES + 3];
            let mut mask = 0u32;
            for lane in 0..LANES {
                mask |= u32::from(self.candidate(load(&block[lane..]))) << lane;
            }
            while mask != 0 {
                let lane = mask.trailing_zeros() as usize;
                if pos + lane > limit {
                    return true;
                }
                if !verify(pos + lane, load(&block[lane..]), &mut limit) {
                    return false;
                }
                mask &= mask - 1;
            }
            pos += LANES;
            if pos > limit {
                return true;
            }
        }
        while pos <= limit && pos + 4 <= bytes.len() {
            let x = load(&bytes[pos..]);
            if self.candidate(x) && !verify(pos, x, &mut limit) {
                return false;
            }
            pos += 1;
        }
        if pos <= limit && pos + 3 == bytes.len() {
            let x = load_three(&bytes[pos..]);
            if self.candidate(x) && !verify(pos, x, &mut limit) {
                return false;
            }
        }
        true
    }

    // None requests a replay. Some(None) is a proven miss. For an earliest
    // hit at s, any competitor must have its anchor at or before s + max_offset.
    pub(crate) fn first(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        any: bool,
    ) -> Option<Option<Hit>> {
        let mut best: Option<Hit> = None;
        let key = |h: Hit| (h.start, h.end, h.pattern);
        self.scan(patterns, text, |hit| {
            let current = best.get_or_insert(hit);
            if key(hit) < key(*current) {
                *current = hit;
            }
            if any {
                0
            } else if current.start == 0 {
                // Only a shorter prefix can win, and its anchor must
                // fit inside the current match.
                current.end - 3
            } else {
                current.start + self.max_offset
            }
        })
        .then_some(best)
    }
}

fn load_three(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0])
}

impl super::Index {
    pub(crate) fn supports_windows(&self) -> bool {
        matches!(self.unfiltered_dfa(), Some((_, super::Start::Any)))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/window.rs"]
mod tests;
