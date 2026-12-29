// Independent parser for the pinned normalization text. Only the sparse
// page indicator and read lookup are needed by the candidate.
use std::{collections::BTreeMap,sync::LazyLock};
struct Map {
    top: Vec<[u8;2]>,
    values: BTreeMap<char, &'static str>,
}
impl Map {
    fn lookup(&self,ch: char)->Option<&'static str> { self.values.get(&ch).copied() }
}
static NORMALIZE: LazyLock<Map> = LazyLock::new(||{
    let mut top=vec![[0,0];4352];
    let mut values=BTreeMap::new();
    for line in include_str!(env!("PINNED_NORMALIZE")).lines() {
        let (key,out)=line.split_once('\t').unwrap();
        let key=key.parse::<char>().unwrap();
        top[key as usize/256]=[1,0];values.insert(key,out);
    }
    assert_eq!(values.len(),6432);
    Map{top,values}
});
mod impact {
//! Rule out edits that can supply any symbol of a stable prefix dictionary.
//! A negative probe permits using the original source. Any candidate leaves
//! the entire input to the ordinary normalization path.

use super::NORMALIZE;

type Rows = [[u8; 64]; 3];
type Kernel = unsafe fn(&Rows, &[u8]) -> bool;

pub(crate) struct Impact {
    rows: Rows,
    scan: Kernel,
    empty: bool,
}

impl Impact {
    // The caller requires nonempty NORMALIZE replacements, stable terms
    // and no transformed guards. Only a changed scalar whose replacement
    // touches the dictionary alphabet can affect its occurrences.
    pub(crate) fn build(text: &str) -> Option<Box<Self>> {
        let scan = kernel()?;
        let mut alphabet = vec![0u64; 1024];
        for c in text.chars() {
            *alphabet.get_mut(c as usize / 64)? |= 1 << (c as usize % 64);
        }
        let present = |c: char| {
            alphabet
                .get(c as usize / 64)
                .is_some_and(|word| word & (1 << (c as usize % 64)) != 0)
        };
        let mut keys = Vec::new();
        for (page, &id) in NORMALIZE.top.iter().enumerate() {
            if id == [0; 2] {
                continue;
            }
            for offset in 0..256 {
                let Some(c) = char::from_u32((page * 256 + offset) as u32) else {
                    continue;
                };
                if NORMALIZE.lookup(c).is_some_and(|v| v.chars().any(present)) {
                    let mut buf = [0; 4];
                    keys.push(*c.encode_utf8(&mut buf).as_bytes().first_chunk::<3>()?);
                }
            }
        }
        // One bit per lead. Spend spare bits on sparse rows so that a
        // single key does not admit a whole 64-character neighborhood.
        let leads = || keys.chunk_by(|a, b| a[0] == b[0]);
        let mut next = leads().count();
        let mut rows = [[0; 64]; 3];
        for (i, group) in leads().enumerate() {
            let shared = 1u8.checked_shl(i as u32)?;
            for pair in group.chunk_by(|a, b| a[1] == b[1]) {
                let bit = if pair.len() == 1 && next < 8 {
                    next += 1;
                    1 << (next - 1)
                } else {
                    shared
                };
                for key in pair {
                    for (row, &byte) in rows.iter_mut().zip(key) {
                        row[usize::from(byte & 63)] |= bit;
                    }
                }
            }
        }
        Some(Box::new(Self {
            rows,
            scan,
            empty: keys.is_empty(),
        }))
    }

    pub(crate) fn clear(&self, text: &str) -> bool {
        if self.empty {
            return true;
        }
        if text.len() < 128 {
            return false;
        }
        // SAFETY: construction selected this kernel by feature detection.
        unsafe { (self.scan)(&self.rows, text.as_bytes()) }
    }
}

fn kernel() -> Option<Kernel> {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if std::is_x86_feature_detected!("avx512vbmi")
            && std::is_x86_feature_detected!("avx512bw")
            && std::is_x86_feature_detected!("avx512f")
        {
            return Some(vbmi);
        }
        if std::is_x86_feature_detected!("avx2") {
            return Some(avx2);
        }
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        Some(neon)
    }
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        None
    }
}

// Each block checks N - 2 consecutive starts. Cover the tail with an
// overlapping block. The last two bytes cannot begin a three-byte key.
#[cfg(any(
    target_arch = "x86",
    target_arch = "x86_64",
    all(target_arch = "aarch64", target_feature = "neon")
))]
#[inline(always)]
fn scan<const N: usize>(bytes: &[u8], possible: impl Fn(&[u8; N]) -> bool) -> bool {
    let Some(last) = bytes.len().checked_sub(N) else {
        return false;
    };
    let mut at = 0;
    loop {
        if possible(bytes[at..].first_chunk().unwrap()) {
            return false;
        }
        if at == last {
            return true;
        }
        at = (at + N - 2).min(last);
    }
}

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx512vbmi,avx512bw,avx512f")]
unsafe fn vbmi(rows: &Rows, bytes: &[u8]) -> bool {
    // SAFETY: each table row and each of the three shifted inputs
    // contains at least 64 readable bytes.
    unsafe {
        let [first, second, third] = rows
            .each_ref()
            .map(|row| _mm512_loadu_si512(row.as_ptr().cast()));
        scan(bytes, |block: &[u8; 66]| {
            let p = block.as_ptr();
            let a = _mm512_loadu_si512(p.cast());
            let b = _mm512_loadu_si512(p.add(1).cast());
            let c = _mm512_loadu_si512(p.add(2).cast());
            let lead = _mm512_permutexvar_epi8(a, first);
            let mid = _mm512_permutexvar_epi8(b, second);
            let end = _mm512_permutexvar_epi8(c, third);
            let starts = _mm512_cmpge_epu8_mask(a, _mm512_set1_epi8(-32));
            starts & _mm512_test_epi8_mask(lead, _mm512_and_si512(mid, end)) != 0
        })
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn avx2(rows: &Rows, bytes: &[u8]) -> bool {
    // Fold each table to sixteen slots for each shuffle lane. Recheck
    // positives against the complete tables before giving up.
    // SAFETY: 64 bytes per table cover both loads and 34 input bytes
    // cover all three 32-byte loads, including the last shifted one.
    unsafe {
        let [first, second, third] = rows.each_ref().map(|row| {
            let p = row.as_ptr();
            let half = _mm256_or_si256(
                _mm256_loadu_si256(p.cast()),
                _mm256_loadu_si256(p.add(32).cast()),
            );
            _mm256_broadcastsi128_si256(_mm_or_si128(
                _mm256_castsi256_si128(half),
                _mm256_extracti128_si256::<1>(half),
            ))
        });
        scan(bytes, |block: &[u8; 34]| {
            let p = block.as_ptr();
            let a = _mm256_loadu_si256(p.cast());
            let b = _mm256_loadu_si256(p.add(1).cast());
            let c = _mm256_loadu_si256(p.add(2).cast());
            let top = _mm256_set1_epi8(-32);
            let starts = _mm256_cmpeq_epi8(_mm256_and_si256(a, top), top);
            let lookup =
                |row, x| _mm256_shuffle_epi8(row, _mm256_and_si256(x, _mm256_set1_epi8(15)));
            let hit = _mm256_and_si256(
                _mm256_and_si256(starts, lookup(first, a)),
                _mm256_and_si256(lookup(second, b), lookup(third, c)),
            );
            let mut mask =
                !_mm256_movemask_epi8(_mm256_cmpeq_epi8(hit, _mm256_setzero_si256())) as u32;
            while mask != 0 {
                let i = mask.trailing_zeros() as usize;
                if rows[0][usize::from(block[i] & 63)]
                    & rows[1][usize::from(block[i + 1] & 63)]
                    & rows[2][usize::from(block[i + 2] & 63)]
                    != 0
                {
                    return true;
                }
                mask &= mask - 1;
            }
            false
        })
    }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
unsafe fn neon(rows: &Rows, bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;
    // SAFETY: each table contains four complete vectors and all three
    // shifted 16-byte loads fit in the 18-byte block.
    unsafe {
        let [first, second, third] = rows.each_ref().map(|row| vld1q_u8_x4(row.as_ptr()));
        scan(bytes, |block: &[u8; 18]| {
            let p = block.as_ptr();
            // Bytes below C0 wrap out of range. The two-byte leader
            // slots are empty because construction rejects such keys.
            let a = vsubq_u8(vld1q_u8(p), vdupq_n_u8(192));
            let b = vandq_u8(vld1q_u8(p.add(1)), vdupq_n_u8(63));
            let c = vandq_u8(vld1q_u8(p.add(2)), vdupq_n_u8(63));
            let tail = vandq_u8(vqtbl4q_u8(second, b), vqtbl4q_u8(third, c));
            vmaxvq_u8(vandq_u8(vqtbl4q_u8(first, a), tail)) != 0
        })
    }
}

mod tests {
use super::*;

#[test]
fn supported_probes_preserve_every_relevant_key_and_tail() {
    let alphabet = "株式会社丽十カタカナ";
    let Some(mut impact) = Impact::build(alphabet) else {
        assert!(kernel().is_none());
        return;
    };
    let kernels = [
        Some(impact.scan),
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        std::is_x86_feature_detected!("avx2").then_some(avx2 as Kernel),
    ];
    let keys: Vec<_> = (0..=0x10ffff)
        .filter_map(char::from_u32)
        .filter(|&c| {
            NORMALIZE
                .lookup(c)
                .is_some_and(|v| v.chars().any(|x| alphabet.contains(x)))
        })
        .collect();
    assert!(keys.contains(&'㍿') && keys.contains(&'丽'));
    for scan in kernels.into_iter().flatten() {
        impact.scan = scan;
        assert!(!impact.clear(&" ".repeat(127)));
        assert!(impact.clear(&" ".repeat(128)));
        for &key in &keys {
            for i in 0..132 {
                let text = format!("{}{key}{}", " ".repeat(i), " ".repeat(132 - i));
                assert!(!impact.clear(&text), "{key} at {i}");
                let tail = format!("{}{key}", " ".repeat(128 + i));
                assert!(!impact.clear(&tail), "tail {key} at {i}");
            }
        }
    }
}

#[test]
fn empty_alphabet_preimage_and_unsupported_keys() {
    assert!(Impact::build("α").is_none()); // two-byte capital alpha
    assert!(Impact::build("a").is_none()); // one-byte capital A
    assert!(Impact::build("🐱").is_none()); // the bitmap is BMP only
    if let Some(probe) = Impact::build("東京") {
        assert!(probe.empty);
        assert!(probe.clear("丽㍿Ａα"));
    }
}
}}
