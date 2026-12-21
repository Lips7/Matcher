//! Necessary conditions for the first two three-byte scalars of a literal.
//! False positives are resolved by the original overlapping scanner.

pub(crate) struct PairFilter {
    masks: [[u8; 64]; 2],
    pairs: [u16; 4096],
}

// The last continuation bytes select the slot. Its tag keeps the
// remaining continuation bits and a checksum of the two leading bytes.
// Collisions must admit either prefix, including tags 0 and u16::MAX.
fn key(bytes: &[u8]) -> (usize, u16) {
    let slot = usize::from(bytes[2] & 63) * 64 + usize::from(bytes[5] & 63);
    let tag = (u16::from(bytes[1] & 63) << 10)
        | (u16::from(bytes[4] & 63) << 4)
        | u16::from((bytes[0] ^ bytes[3]) & 15);
    (slot, tag.max(1))
}

impl PairFilter {
    pub(super) fn build(literals: &[&str]) -> Option<Box<Self>> {
        // The byte masks lose selectivity for larger dictionaries.
        if !cfg!(all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        )) || literals.len() > 1024
            || !literals.iter().all(|s| {
                let b = s.as_bytes();
                b.len() >= 6 && b[0] & 0xf0 == 0xe0 && b[3] & 0xf0 == 0xe0
            })
        {
            return None;
        }
        let mut filter = Box::new(Self {
            masks: [[0; 64]; 2],
            pairs: [0; 4096],
        });
        for s in literals {
            let b = s.as_bytes();
            filter.masks[0][usize::from(b[1] & 63)] |= 1 << (b[5] & 7);
            filter.masks[1][usize::from(b[2] & 63)] |= 1 << (b[4] & 7);
            let (slot, tag) = key(b);
            let prior = &mut filter.pairs[slot];
            *prior = if *prior == 0 || *prior == tag {
                tag
            } else {
                u16::MAX
            };
        }
        Some(filter)
    }

    #[inline]
    fn possible(&self, b: &[u8]) -> bool {
        if b[0] & 0xf0 != 0xe0 || b[3] & 0xf0 != 0xe0 {
            return false;
        }
        let (slot, tag) = key(b);
        let saved = self.pairs[slot];
        saved == tag || saved == u16::MAX
    }

    #[inline]
    pub(super) fn offset(&self, text: &str) -> Option<usize> {
        let b = text.as_bytes();
        // Each vector checks 16 starts with five bytes of lookahead.
        let tail = if cfg!(all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        )) {
            b.len().saturating_sub(5) / 16 * 16
        } else {
            0
        };
        #[cfg(all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        ))]
        if tail != 0 {
            use std::arch::aarch64::*;
            // SAFETY: NEON is enabled on this target. Both tables contain
            // exactly 64 bytes. Each iteration has 16 starts plus five bytes
            // of lookahead, including the last byte of the second scalar.
            unsafe {
                let load = |p: *const u8| {
                    uint8x16x4_t(
                        vld1q_u8(p),
                        vld1q_u8(p.add(16)),
                        vld1q_u8(p.add(32)),
                        vld1q_u8(p.add(48)),
                    )
                };
                let a = load(self.masks[0].as_ptr());
                let c = load(self.masks[1].as_ptr());
                let bit = |x| {
                    vshlq_u8(
                        vdupq_n_u8(1),
                        vreinterpretq_s8_u8(vandq_u8(x, vdupq_n_u8(7))),
                    )
                };
                for i in (0..tail).step_by(16) {
                    // Check two necessary byte-pair memberships for all
                    // 16 possible starts. Subtracting 128 maps UTF-8
                    // continuation bytes to their six payload bits.
                    let get = |j| vsubq_u8(vld1q_u8(b.as_ptr().add(i + j)), vdupq_n_u8(128));
                    let low = vtstq_u8(vqtbl4q_u8(a, get(1)), bit(get(5)));
                    let high = vtstq_u8(vqtbl4q_u8(c, get(2)), bit(get(4)));
                    let valid = vandq_u8(low, high);
                    if vmaxvq_u8(valid) != 0 {
                        // Pack four identical bits per byte, retaining one per
                        // lane.
                        let packed = vshrn_n_u16::<4>(vreinterpretq_u16_u8(valid));
                        let mut mask =
                            vget_lane_u64::<0>(vreinterpret_u64_u8(packed)) & 0x1111111111111111;
                        while mask != 0 {
                            let at = i + (mask.trailing_zeros() as usize / 4);
                            if self.possible(&b[at..]) {
                                return Some(at);
                            }
                            mask &= mask - 1;
                        }
                    }
                }
            }
        }
        b[tail..]
            .windows(6)
            .position(|w| self.possible(w))
            .map(|j| tail + j)
    }
}
