// Independent start positions are enough for a plain dictionary. Each ID
// has a fixed width, so visiting in start order preserves its earliest span.
use std::ops::{ControlFlow, Range};

use super::{Hit, quads::Continuations};

// Borrow the packed dictionary in scanner order without copying its bytes.
#[derive(Clone, Copy)]
pub(crate) struct Patterns<'a> {
    pub(crate) text: &'a str,
    pub(crate) ends: &'a [u32],
}

impl Patterns<'_> {
    pub(crate) fn range(self, id: usize) -> Range<usize> {
        let start = if id == 0 { 0 } else { self.ends[id - 1] };
        start as usize..self.ends[id] as usize
    }
}

pub(crate) struct PrefixIndex {
    long_filter: bool,
    continuations: Option<Box<Continuations>>,
    shared: Option<Box<memchr::memmem::Finder<'static>>>,
    tags: Box<[u8]>,
    heads: Box<[u32]>,
    next: Box<[u32]>,
}

// Group adjacent tags under one chain head. Only a positive tag
// needs the head and the exact spelling checks.
const HEAD_SHIFT: usize = 3;
const SHORT_TAG: u8 = 0b01;
const LONG_TAG: u8 = 0b10;

// Each byte with high nibble 1110 starts a three-byte UTF-8 scalar.
// After clearing low nibbles, every nonzero lane is at least 16, so a
// borrow from a preceding zero cannot turn it into a false positive.
#[inline]
fn triple_starts(word: u64) -> u64 {
    let x = (word ^ 0xe0e0_e0e0_e0e0_e0e0) & 0xf0f0_f0f0_f0f0_f0f0;
    x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080
}

// Put the six relevant bytes in the high bits. In the wide path the
// shift can fold into the hash multiplier and drops both following bytes.
fn short_key(bytes: &[u8]) -> u64 {
    if let Some(&word) = bytes.first_chunk::<8>() {
        return u64::from_le_bytes(word) << 16;
    }
    let lo = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    let hi = u16::from_le_bytes(bytes[4..6].try_into().unwrap());
    (u64::from(lo) << 16) | (u64::from(hi) << 48)
}

fn long_key(bytes: &[u8]) -> u64 {
    // Mix the ninth byte into the fourth (a UTF-8 leading byte).
    u64::from_le_bytes(bytes[..8].try_into().unwrap()) ^ (u64::from(bytes[8]) << 24)
}

impl PrefixIndex {
    pub(crate) fn build(words: &[&str]) -> Option<Box<Self>> {
        Self::build_at(words, 0)
    }

    pub(crate) fn build_at(words: &[&str], base: usize) -> Option<Box<Self>> {
        if words.len() < 128 {
            return None;
        }
        Self::compile(words, base, false)
    }

    // A literal view already has an exact fallback. Allow an auxiliary
    // prefix table without a continuation filter within the scanner
    // budget. Charge the rounded tag and head arrays, plus the chain,
    // end offset and maximum copied spelling length per entry. Budget
    // at two tags per head to keep auxiliary eligibility unchanged.
    pub(super) fn auxiliary(words: &[&str]) -> Option<Box<Self>> {
        if words.len() < 128 {
            return Self::filtered(words);
        }
        let slots = words.len().checked_next_power_of_two()?;
        if slots > super::plan::AUX_DFA_TRANSITION_BYTES / (32 + 16 * 4 + 8 + 64) {
            return None;
        }
        Self::build(words)
    }

    // Standalone groups retain their ordinary scanner unless we can
    // probe the four continuation bytes of the first two scalars.
    pub(super) fn filtered(words: &[&str]) -> Option<Box<Self>> {
        if words.len() < 8 {
            return None;
        }
        Self::compile(words, 0, true)
    }

    fn compile(words: &[&str], base: usize, require_filter: bool) -> Option<Box<Self>> {
        // Bound both the allocation and the amount of exact verification
        // per bucket. Keep the primary automaton for less selective sets.
        if !words.iter().all(|word| {
            let b = word.as_bytes();
            (6..=64).contains(&b.len()) && b[0] >> 4 == 14 && b[3] >> 4 == 14
        }) {
            return None;
        }
        // A shared suffix can reject a whole document with one search.
        let last = words[0].chars().next_back()?;
        if words.iter().all(|word| word.ends_with(last)) {
            return None;
        }
        // A capped count of one proves a common initial only if the
        // cap itself allows observing a second distinct initial.
        let target = (words.len() / 4).clamp(2, 1024);
        let distinct = |width| {
            words
                .chunk_by(|a, b| a.as_bytes()[..width] == b.as_bytes()[..width])
                .take(target)
                .count()
        };
        let initials = distinct(3);
        let long_filter = initials < target;
        // With clustered initials, require diverse pairs and probe nine
        // bytes to reject near misses that share the first two scalars.
        if long_filter && (words.iter().any(|w| w.len() < 9) || distinct(6) < target) {
            return None;
        }
        let size = words.len().checked_next_power_of_two()?;
        if size > 1 << 20 {
            return None;
        }
        // NEON checks 16 starts per block. For ordinary prefix tables
        // the scalar tag probes cost less than filtering them first.
        // Standalone groups still need the filter to replace their index.
        let continuations = if long_filter || (!require_filter && cfg!(target_arch = "aarch64")) {
            None
        } else {
            Continuations::build(words)
        };
        if require_filter && continuations.is_none() {
            return None;
        }
        let mut result = Self {
            long_filter,
            continuations,
            shared: (initials == 1).then(|| {
                Box::new(memchr::memmem::Finder::new(&words[0].as_bytes()[..3]).into_owned())
            }),
            tags: vec![0; size * 32].into_boxed_slice(),
            heads: vec![0; (size * 32) >> HEAD_SHIFT].into_boxed_slice(),
            // Global ordinals keep verification identical for split and pure indexes.
            next: vec![0; base + words.len()].into_boxed_slice(),
        };
        // Store the number of successors per word instead of a counter per sparse bucket.
        let mut successors = vec![0u8; words.len()];
        // Prepend in reverse dictionary order. At a given start every matching
        // shorter literal precedes its extensions, even on a hash collision.
        for (id, word) in words.iter().enumerate().rev() {
            let b = word.as_bytes();
            let short = result.hash(short_key(b));
            let key = if b.len() >= 9 {
                result.hash(long_key(b))
            } else {
                short
            };
            // When the short key is the probe, long words share its slot. The tag
            // routes a hit there through the long-key verifier as well.
            let tag = if b.len() >= 9 { LONG_TAG } else { SHORT_TAG };
            let probe = if long_filter { key } else { short };
            result.tags[probe] |= tag;
            let bucket = key >> HEAD_SHIFT;
            let head = result.heads[bucket];
            if head != 0 {
                let length = successors[(head - 1) as usize - base] + 1;
                if length == 64 {
                    return None;
                }
                successors[id] = length;
            }
            let id = base + id;
            result.next[id] = head;
            result.heads[bucket] = id as u32 + 1;
        }
        Some(Box::new(result))
    }

    #[inline(always)]
    fn hash(&self, key: u64) -> usize {
        let bits = self.tags.len().trailing_zeros();
        (key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - bits)) as usize
    }

    fn tags_at(&self, hash: usize) -> u8 {
        self.tags[hash]
    }

    pub(super) fn filters_starts(&self) -> bool {
        self.continuations.is_some()
    }

    pub(crate) fn first(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
        // A common literal can settle in the first few bytes. Keep
        // the immediate lookup before paying for a full SIMD block.
        let hit = |id, r: Range<usize>| ControlFlow::Break(Hit::new(r.start, r.end, id));
        if self.long_filter {
            self.scan::<9, true, _>(patterns, text, hit)
        } else {
            self.scan::<6, true, _>(patterns, text, hit)
        }
        .break_value()
    }

    pub(crate) fn visit<B>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if self.long_filter {
            self.scan::<9, false, B>(patterns, text, hit)
        } else {
            self.scan::<6, false, B>(patterns, text, hit)
        }
    }

    fn scan<const WIDTH: usize, const FIRST: bool, B>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        mut hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let probe = |b: &[u8]| {
            self.hash(if WIDTH == 9 {
                long_key(b)
            } else {
                short_key(b)
            })
        };
        let bytes = text.as_bytes();
        if bytes.len() >= 256 && bytes[0].is_ascii() && text.is_ascii() {
            return ControlFlow::Continue(());
        }
        let mut verify = |pos: usize, key: usize, tags: u8| {
            let tail = &bytes[pos..];
            let short_bucket = key >> HEAD_SHIFT;
            let short_enabled = WIDTH == 6 && tags & SHORT_TAG != 0;
            let long_enabled = tags & LONG_TAG != 0 && (WIDTH == 9 || tail.len() >= 9);
            let long_bucket = if WIDTH == 6 && long_enabled {
                self.hash(long_key(tail)) >> HEAD_SHIFT
            } else {
                short_bucket
            };
            let mut scan_bucket = |bucket| -> ControlFlow<B> {
                let mut link = self.heads[bucket];
                while link != 0 {
                    let id = (link - 1) as usize;
                    let pattern = &patterns.text.as_bytes()[patterns.range(id)];
                    // Every probe already has six bytes. Compare the full
                    // two-scalar key directly for the shortest dictionary entries.
                    let matches = if pattern.len() == 6 {
                        short_key(tail) == short_key(pattern)
                    } else {
                        tail.starts_with(pattern)
                    };
                    if matches {
                        hit(id, pos..pos + pattern.len())?;
                    }
                    link = self.next[id];
                }
                ControlFlow::Continue(())
            };
            if short_enabled {
                scan_bucket(short_bucket)?;
            }
            if long_enabled && (!short_enabled || long_bucket != short_bucket) {
                scan_bucket(long_bucket)?;
            }
            ControlFlow::Continue(())
        };
        // A three-byte UTF-8 scalar cannot overlap itself. Its occurrences
        // enumerate all candidate starts without probing unrelated bytes.
        if let Some(shared) = &self.shared {
            for pos in shared.find_iter(&bytes[..bytes.len().saturating_sub(WIDTH - 3)]) {
                let key = probe(&bytes[pos..]);
                let tags = self.tags_at(key);
                if tags != 0 {
                    verify(pos, key, tags)?;
                }
            }
            return ControlFlow::Continue(());
        }
        let mut pos = 0;
        if WIDTH == 6
            && !FIRST
            && let Some(filter) = &self.continuations
        {
            pos = filter.scan(bytes, |at| {
                let key = probe(&bytes[at..]);
                let tags = self.tags_at(key);
                if tags != 0 {
                    verify(at, key, tags)?;
                }
                ControlFlow::Continue(())
            })?;
        }
        // Reserve a complete key at byte 7 and a wide load at byte 6.
        while pos + (7 + WIDTH).max(6 + 8) <= bytes.len() {
            let word = u64::from_le_bytes(bytes[pos..pos + 8].try_into().unwrap());
            // In valid UTF-8, three-byte leads at 0, 3 and 6 force all
            // other bytes through 8 to be continuations. Only sparse
            // blocks need the full mask of candidate starts.
            if word & 0x00f0_0000_f000_00f0 == 0x00e0_0000_e000_00e0 {
                let block = &bytes[pos..pos + 6 + WIDTH.max(8)];
                let keys = [0, 3, 6].map(|i| probe(&block[i..]));
                let tags = keys.map(|key| self.tags_at(key));
                if tags.into_iter().fold(0u8, |a, b| a | b) != 0 {
                    for i in 0..3 {
                        if tags[i] != 0 {
                            verify(pos + i * 3, keys[i], tags[i])?;
                        }
                    }
                }
                pos += 9;
                continue;
            }
            // For sparse blocks only visit actual starts, in byte order.
            let mut mask = triple_starts(word);
            while mask != 0 {
                let start = pos + mask.trailing_zeros() as usize / 8;
                mask &= mask - 1;
                let key = probe(&bytes[start..]);
                let tags = self.tags_at(key);
                if tags != 0 {
                    verify(start, key, tags)?;
                }
            }
            pos += 8;
        }
        while pos + WIDTH <= bytes.len() {
            if bytes[pos] >> 4 == 14 {
                let key = probe(&bytes[pos..]);
                let tags = self.tags_at(key);
                if tags != 0 {
                    verify(pos, key, tags)?;
                }
                pos += 3;
            } else {
                pos += 1;
            }
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/prefix.rs"]
mod tests;
