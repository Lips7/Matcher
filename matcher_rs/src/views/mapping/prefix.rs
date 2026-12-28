//! Skip a prefix with no mapped scalars before entering the ordinary walk.
//! Each first-byte row contains eight classes for the next byte. ASCII
//! matches every class. Non-ASCII hits still require exact verification.

type Table = [u8; 256];

#[inline(never)]
pub(super) fn untested(text: &str, bit: u16) -> &str {
    &text[skip(text, bit)..]
}

#[inline(always)]
fn skip(text: &str, bit: u16) -> usize {
    const PREFIX: &[Table] = include_bytes!(concat!(env!("OUT_DIR"), "/transform_prefix.bin"))
        .as_chunks::<256>()
        .0;
    debug_assert!(bit.is_power_of_two());
    let table = &PREFIX[bit.trailing_zeros() as usize];
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx512vbmi")
        && std::is_x86_feature_detected!("avx512bw")
        && std::is_x86_feature_detected!("avx512f")
    {
        // SAFETY: the CPU supports this scanner.
        return unsafe { vbmi(text, bit, table) };
    }
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        // SAFETY: the CPU supports this scanner.
        return unsafe { avx2(text, bit, table) };
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon(text, bit, table)
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        0
    }
}

// A block includes the byte after its final candidate start. Stop at a
// dense block so that the scalar walk can decode its characters in order.
#[inline(always)]
fn scan<const N: usize>(text: &str, bit: u16, candidates: impl Fn(&[u8; N]) -> u64) -> usize {
    let mut base = 0;
    while let Some(block) = text.as_bytes()[base..].first_chunk::<N>() {
        let mut pending = candidates(block);
        if pending == 0 {
            base += N - 1;
            continue;
        }
        if pending.count_ones() as usize > (N - 1) / 8 {
            break;
        }
        while pending != 0 {
            let start = base + pending.trailing_zeros() as usize;
            let ch = text[start..].chars().next().unwrap();
            if super::scalar_mask(ch) & bit != 0 {
                return start;
            }
            pending &= pending - 1;
        }
        base += N - 1;
    }
    // Every lead before base was checked, including a straddling scalar.
    text.ceil_char_boundary(base)
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx512vbmi,avx512bw,avx512f")]
unsafe fn vbmi(text: &str, bit: u16, table: &Table) -> usize {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;
    const CLASS: [u8; 64] = {
        let mut row = [0; 64];
        let mut i = 0;
        while i < 64 {
            row[i] = 1 << (i / 8);
            i += 1;
        }
        row
    };
    // SAFETY: each vector lies fully within the indicated table.
    let (lo, hi, lead, classes) = unsafe {
        let p = table.as_ptr();
        (
            _mm512_loadu_si512(p.cast()),
            _mm512_loadu_si512(p.add(64).cast()),
            _mm512_loadu_si512(p.add(192).cast()),
            _mm512_loadu_si512(CLASS.as_ptr().cast()),
        )
    };

    scan(text, bit, |block: &[u8; 65]| {
        // SAFETY: the 65-byte block includes both unaligned loads.
        let (a, b) = unsafe {
            let p = block.as_ptr();
            (
                _mm512_loadu_si512(p.cast()),
                _mm512_loadu_si512(p.add(1).cast()),
            )
        };
        let ascii = _mm512_permutex2var_epi8(lo, a, hi);
        let non_ascii = _mm512_permutexvar_epi8(a, lead);
        let class = _mm512_permutexvar_epi8(b, classes);
        // The continuation byte range 0x80..0xbf cannot start a scalar.
        let first = _mm512_mask_mov_epi8(
            ascii,
            _mm512_movepi8_mask(a),
            _mm512_maskz_mov_epi8(_mm512_cmpge_epu8_mask(a, _mm512_set1_epi8(-64)), non_ascii),
        );
        _mm512_test_epi8_mask(first, class)
    })
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn avx2(text: &str, bit: u16, table: &Table) -> usize {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    // Only 0xc0..0xff can begin a non-ASCII scalar. One 16-byte row
    // per high nibble, repeated in each shuffle lane, covers this range.
    let rows = std::array::from_fn::<_, 4, _>(|i| {
        let offset = 192 + i * 16;
        // SAFETY: the table contains four complete rows from 192 onward.
        let row = unsafe { _mm_loadu_si128(table[offset..offset + 16].as_ptr().cast()) };
        _mm256_broadcastsi128_si256(row)
    });
    // The low three bits after shifting select 1, 2, 4, ..., 128.
    let classes = _mm256_set1_epi64x(0x8040_2010_0804_0201u64 as i64);
    scan(text, bit, |block: &[u8; 33]| {
        // SAFETY: both unaligned loads fit in this 33-byte block.
        let (a, b) = unsafe {
            let p = block.as_ptr();
            (
                _mm256_loadu_si256(p.cast()),
                _mm256_loadu_si256(p.add(1).cast()),
            )
        };
        let x = _mm256_and_si256(a, _mm256_set1_epi8(15));
        let hi = _mm256_and_si256(a, _mm256_set1_epi8(-16));
        let part = |i: usize| {
            _mm256_and_si256(
                _mm256_cmpeq_epi8(hi, _mm256_set1_epi8((192 + i * 16) as i8)),
                _mm256_shuffle_epi8(rows[i], x),
            )
        };
        let mask = _mm256_or_si256(
            _mm256_or_si256(part(0), part(1)),
            _mm256_or_si256(part(2), part(3)),
        );
        let class = _mm256_shuffle_epi8(
            classes,
            _mm256_and_si256(_mm256_srli_epi16::<3>(b), _mm256_set1_epi8(7)),
        );
        // ASCII_STAGES proves that only uppercase normalization and
        // deletion can act on ASCII. Conservatively admit every ASCII
        // deletion candidate and leave dense blocks to the scalar walk.
        let ascii = if bit == super::Transform::NORMALIZE.bits() {
            _mm256_and_si256(
                _mm256_cmpgt_epi8(a, _mm256_set1_epi8(b'@' as i8)),
                _mm256_cmpgt_epi8(_mm256_set1_epi8(b'[' as i8), a),
            )
        } else if bit == super::Transform::DELETE.bits() {
            _mm256_cmpgt_epi8(a, _mm256_set1_epi8(-1))
        } else {
            _mm256_setzero_si256()
        };
        let hit = _mm256_or_si256(ascii, _mm256_and_si256(mask, class));
        u64::from(!_mm256_movemask_epi8(_mm256_cmpeq_epi8(hit, _mm256_setzero_si256())) as u32)
    })
}

#[cfg(target_arch = "aarch64")]
fn neon(text: &str, bit: u16, table: &Table) -> usize {
    use std::arch::aarch64::*;
    // SAFETY: NEON is enabled, each lookup table has 64 bytes and the
    // 17-byte block below covers both unaligned 16-byte input loads.
    unsafe {
        let p = table.as_ptr();
        let lo = vld1q_u8_x4(p);
        let hi = vld1q_u8_x4(p.add(64));
        let lead = vld1q_u8_x4(p.add(192));
        let weights = vld1_u8([1, 2, 4, 8, 16, 32, 64, 128].as_ptr());
        scan(text, bit, |block: &[u8; 17]| {
            let a = vld1q_u8(block.as_ptr());
            let b = vld1q_u8(block.as_ptr().add(1));
            // Out-of-range indices preserve the previous lookup. No
            // table covers 0x80..0xbf, so continuation bytes stay zero.
            let x = vqtbl4q_u8(lo, a);
            let x = vqtbx4q_u8(x, hi, vsubq_u8(a, vdupq_n_u8(64)));
            let x = vqtbx4q_u8(x, lead, vsubq_u8(a, vdupq_n_u8(192)));
            let shift = vshrq_n_u8::<3>(vandq_u8(b, vdupq_n_u8(63)));
            let class = vshlq_u8(vdupq_n_u8(1), vreinterpretq_s8_u8(shift));
            let hits = vtstq_u8(x, class);
            let mask = |v| u64::from(vaddv_u8(vand_u8(v, weights)));
            mask(vget_low_u8(hits)) | (mask(vget_high_u8(hits)) << 8)
        })
    }
}

#[cfg(all(test, any(target_arch = "x86", target_arch = "x86_64")))]
#[path = "../../../tests/unit/views/mapping/prefix.rs"]
mod tests;
