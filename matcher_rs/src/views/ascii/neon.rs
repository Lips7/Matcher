#[target_feature(enable = "neon")]
pub(super) fn has_uppercase(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;

    let a = vdupq_n_u8(b'A');
    let z = vdupq_n_u8(b'Z' - b'A');
    let upper = |block| vcleq_u8(vsubq_u8(block, a), z);
    let (blocks, tail) = bytes.as_chunks::<16>();
    let Some((first, blocks)) = blocks.split_first() else {
        return bytes.iter().any(u8::is_ascii_uppercase);
    };
    if vmaxvq_u8(upper(load(first))) != 0 {
        return true;
    }
    let (groups, blocks) = blocks.as_chunks::<4>();
    for group in groups {
        let x = upper(load(&group[0]));
        let y = upper(load(&group[1]));
        let z = upper(load(&group[2]));
        let w = upper(load(&group[3]));
        if vmaxvq_u8(vorrq_u8(vorrq_u8(x, y), vorrq_u8(z, w))) != 0 {
            return true;
        }
    }
    for block in blocks {
        if vmaxvq_u8(upper(load(block))) != 0 {
            return true;
        }
    }
    tail.iter().any(u8::is_ascii_uppercase)
}

#[inline]
fn load(block: &[u8; 16]) -> std::arch::aarch64::uint8x16_t {
    // SAFETY: the reference points to 16 initialized bytes. NEON loads allow
    // unaligned addresses, and this target enables NEON.
    unsafe { std::arch::aarch64::vld1q_u8(block.as_ptr()) }
}

const DELETE_SHUFFLES: [[u8; 8]; 256] = {
    let mut table = [[255; 8]; 256];
    let mut mask = 0;
    while mask < 256 {
        let mut lane = 0;
        let mut kept = 0;
        while lane < 8 {
            if mask & (1 << lane) != 0 {
                table[mask][kept] = lane as u8;
                kept += 1;
            }
            lane += 1;
        }
        mask += 1;
    }
    table
};

/// Compacts ASCII alphanumeric bytes from complete eight-byte blocks.
/// The caller must provide space for the full input length at `output`.
#[target_feature(enable = "neon")]
pub(super) unsafe fn compact_alnum<const RUNS: bool>(
    blocks: &[[u8; 8]],
    output: *mut u8,
    mut keep_run: impl FnMut(usize, usize),
) -> usize {
    use std::arch::aarch64::*;
    // SAFETY: blocks contain eight initialized ASCII bytes each. The caller
    // reserves the full input length, so each eight-byte store fits even when
    // previous blocks removed bytes.
    unsafe {
        let weights = vld1_u8([1, 2, 4, 8, 16, 32, 64, 128].as_ptr());
        let zero = vdup_n_u8(b'0');
        let a = vdup_n_u8(b'a');
        let case = vdup_n_u8(0x20);
        let mut written = 0;
        for (index, block) in blocks.iter().enumerate() {
            let bytes = vld1_u8(block.as_ptr());
            let digit = vcle_u8(vsub_u8(bytes, zero), vdup_n_u8(9));
            let letter = vcle_u8(vsub_u8(vorr_u8(bytes, case), a), vdup_n_u8(25));
            let mask = vaddv_u8(vand_u8(vorr_u8(digit, letter), weights));
            let indices = vld1_u8(DELETE_SHUFFLES[mask as usize].as_ptr());
            vst1_u8(output.add(written), vtbl1_u8(bytes, indices));
            if RUNS {
                let mut remaining = u16::from(mask);
                while remaining != 0 {
                    let start = remaining.trailing_zeros() as usize;
                    let width = (remaining >> start).trailing_ones() as usize;
                    keep_run(index * 8 + start, index * 8 + start + width);
                    remaining &= !(((1u16 << width) - 1) << start);
                }
            }
            written += mask.count_ones() as usize;
        }
        written
    }
}
