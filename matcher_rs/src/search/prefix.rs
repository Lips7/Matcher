// Independent start positions are enough for a plain dictionary. Each ID
// has a fixed width, so visiting in start order preserves its earliest span.
use std::ops::{ControlFlow, Range};

use super::Hit;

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
    shared: Option<Box<memchr::memmem::Finder<'static>>>,
    filter: Box<[u64]>,
    heads: Box<[u32]>,
    next: Box<[u32]>,
}

// Each byte with high nibble 1110 starts a three-byte UTF-8 scalar.
// After clearing low nibbles, every nonzero lane is at least 16, so a
// borrow from a preceding zero cannot turn it into a false positive.
#[inline]
fn triple_starts(bytes: &[u8]) -> u64 {
    let word = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let x = (word ^ 0xe0e0_e0e0_e0e0_e0e0) & 0xf0f0_f0f0_f0f0_f0f0;
    x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080
}

fn short_key(bytes: &[u8]) -> u64 {
    let lo = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    let hi = u16::from_le_bytes(bytes[4..6].try_into().unwrap());
    u64::from(lo) | (u64::from(hi) << 32)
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
        // Bound both the allocation and the amount of exact verification
        // per bucket. Keep the primary automaton for less selective sets.
        if words.len() < 128
            || !words.iter().all(|word| {
                let b = word.as_bytes();
                (6..=64).contains(&b.len()) && b[0] >> 4 == 14 && b[3] >> 4 == 14
            })
        {
            return None;
        }
        // A shared suffix can reject a whole document with one search.
        let last = words[0].chars().next_back()?;
        if words.iter().all(|word| word.ends_with(last)) {
            return None;
        }
        let target = (words.len() / 4).min(1024);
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
        let mut result = Self {
            long_filter,
            shared: (initials == 1).then(|| {
                Box::new(memchr::memmem::Finder::new(&words[0].as_bytes()[..3]).into_owned())
            }),
            filter: vec![0; size / 2].into_boxed_slice(),
            heads: vec![0; size * 16].into_boxed_slice(),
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
            let probe = if long_filter { key } else { short };
            result.filter[probe / 64] |= 1 << (probe % 64);
            let bucket = key >> 1;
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
        // The filter has two bits per bucket. Use the high bits for both.
        let bits = self.filter.len().trailing_zeros() + 6;
        (key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - bits)) as usize
    }

    fn possible(&self, hash: usize) -> u64 {
        self.filter[hash / 64] & (1 << (hash % 64))
    }

    pub(crate) fn first(&self, patterns: Patterns<'_>, text: &str) -> Option<Hit> {
        self.visit(patterns, text, |id, r| {
            ControlFlow::Break(Hit::new(r.start, r.end, id))
        })
        .break_value()
    }

    pub(crate) fn visit<B>(
        &self,
        patterns: Patterns<'_>,
        text: &str,
        hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if self.long_filter {
            self.scan::<9, B>(patterns, text, hit)
        } else {
            self.scan::<6, B>(patterns, text, hit)
        }
    }

    fn scan<const WIDTH: usize, B>(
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
        let mut verify = |pos: usize, short: usize| {
            let tail = &bytes[pos..];
            let short = short >> 1;
            let long = if WIDTH == 6 && tail.len() >= 9 {
                self.hash(long_key(tail)) >> 1
            } else {
                short
            };
            for bucket in [short, long] {
                let mut link = self.heads[bucket];
                while link != 0 {
                    let id = (link - 1) as usize;
                    let pattern = &patterns.text.as_bytes()[patterns.range(id)];
                    if tail.starts_with(pattern) {
                        hit(id, pos..pos + pattern.len())?;
                    }
                    link = self.next[id];
                }
                if short == long {
                    break;
                }
            }
            ControlFlow::Continue(())
        };
        // A three-byte UTF-8 scalar cannot overlap itself. Its occurrences
        // enumerate all candidate starts without probing unrelated bytes.
        if let Some(shared) = &self.shared {
            for pos in shared.find_iter(&bytes[..bytes.len().saturating_sub(WIDTH - 3)]) {
                let key = probe(&bytes[pos..]);
                if self.possible(key) != 0 {
                    verify(pos, key)?;
                }
            }
            return ControlFlow::Continue(());
        }
        let mut pos = 0;
        // Reserve a complete key at byte 7 and a wide load at byte 6.
        while pos + (7 + WIDTH).max(6 + 8) <= bytes.len() {
            let mut mask = triple_starts(&bytes[pos..]);
            // Three adjacent scalars expose independent lookups. Byte 8
            // must be a continuation byte, so this path can consume nine.
            if mask == 0x0080_0000_8000_0080 {
                let block = &bytes[pos..pos + 6 + WIDTH.max(8)];
                let keys = [0, 3, 6].map(|i| {
                    if WIDTH == 6 {
                        self.hash(
                            u64::from_le_bytes(block[i..i + 8].try_into().unwrap())
                                & 0xffff_ffff_ffff,
                        )
                    } else {
                        probe(&block[i..])
                    }
                });
                let flags = keys.map(|key| self.possible(key));
                if flags.into_iter().fold(0, |a, b| a | b) != 0 {
                    for i in 0..3 {
                        if flags[i] != 0 {
                            verify(pos + i * 3, keys[i])?;
                        }
                    }
                }
                pos += 9;
                continue;
            }
            // For sparse blocks only visit actual starts, in byte order.
            while mask != 0 {
                let start = pos + mask.trailing_zeros() as usize / 8;
                mask &= mask - 1;
                let key = probe(&bytes[start..]);
                if self.possible(key) != 0 {
                    verify(start, key)?;
                }
            }
            pos += 8;
        }
        while pos + WIDTH <= bytes.len() {
            if bytes[pos] >> 4 == 14 {
                let key = probe(&bytes[pos..]);
                if self.possible(key) != 0 {
                    verify(pos, key)?;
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
