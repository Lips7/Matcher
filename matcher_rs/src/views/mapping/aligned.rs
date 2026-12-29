//! Fold one- and two-byte case pairs in parallel without changing source
//! coordinates. Only the generated table decides which pairs qualify.
//! Other width-preserving scalar edits write their own complete bytes.
//! Expansions and width changes use the ordinary source map.

use super::{NORMALIZE, TextBuffer, Transform};

#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
pub(in crate::views) unsafe fn normalize<'a>(
    text: &'a str,
    buffer: &mut TextBuffer,
) -> Option<std::borrow::Cow<'a, str>> {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;
    use std::borrow::Cow;
    const PREFIX: &[[u8; 256]] = include_bytes!(concat!(env!("OUT_DIR"), "/transform_prefix.bin"))
        .as_chunks()
        .0;
    const MAPS: &[[u8; 64]] = include_bytes!(concat!(env!("OUT_DIR"), "/normalize_aligned.bin"))
        .as_chunks()
        .0;
    const CLASSES: [u8; 64] = {
        let mut bytes = [0u8; 64];
        let mut i = 0;
        while i < 64 {
            bytes[i] = 1 << (i >> 3);
            i += 1;
        }
        bytes
    };
    let table = &PREFIX[Transform::NORMALIZE.bits().trailing_zeros() as usize];
    // SAFETY: every table row contains exactly one vector.
    let load = |row: &[u8; 64]| unsafe { _mm512_loadu_si512(row.as_ptr().cast()) };
    let (first, classes) = (load(table[192..].try_into().unwrap()), load(&CLASSES));
    let lead = load(&MAPS[0]);
    let tail = load(&MAPS[1]);
    let second = load(&MAPS[2]);
    let third = load(&MAPS[3]);
    fn copy(text: &str, buffer: &mut TextBuffer) -> Vec<u8> {
        let mut tmp = buffer.take(text.len());
        tmp.push_str(text);
        tmp.into_bytes()
    }
    let mut result: Option<Vec<u8>> = None;
    let mut carry = 0;
    let mut offset = 0;
    while offset < text.len() {
        let rest = &text.as_bytes()[offset..];
        let mut pad = [0u8; 66];
        let block = if let Some(bytes) = rest.first_chunk::<66>() {
            bytes
        } else {
            pad[..rest.len()].copy_from_slice(rest);
            &pad
        };
        // SAFETY: these three overlapping vectors fit in 66 initialized bytes.
        let (a, b, c) = unsafe {
            let ptr = block.as_ptr();
            (
                _mm512_loadu_si512(ptr.cast()),
                _mm512_loadu_si512(ptr.add(1).cast()),
                _mm512_loadu_si512(ptr.add(2).cast()),
            )
        };
        // The normal prefix test covers the lead and three bits of
        // its successor. For four-byte scalars also check the middle
        // pair to separate common supplementary characters from keys.
        let short = _mm512_test_epi8_mask(
            _mm512_permutexvar_epi8(a, first),
            _mm512_permutexvar_epi8(b, classes),
        );
        let long = _mm512_test_epi8_mask(
            _mm512_permutexvar_epi8(b, second),
            _mm512_permutexvar_epi8(c, third),
        );
        let start = _mm512_cmpge_epu8_mask(a, _mm512_set1_epi8(-64));
        let four = _mm512_cmpge_epu8_mask(a, _mm512_set1_epi8(-16));
        let upper = _mm512_cmple_epu8_mask(
            _mm512_sub_epi8(a, _mm512_set1_epi8(65)),
            _mm512_set1_epi8(25),
        );
        // Select only UTF-8 leads. The table gives each admitted
        // two-byte lead a distinct bit. Low six bits identify the
        // entire continuation payload on validated UTF-8.
        let aligned = start
            & _mm512_test_epi8_mask(
                _mm512_permutexvar_epi8(a, lead),
                _mm512_permutexvar_epi8(b, tail),
            );
        let mut pending = start & short & (!four | long) & !aligned;
        while pending != 0 {
            let pos = offset + pending.trailing_zeros() as usize;
            let ch = text[pos..].chars().next().unwrap();
            if let Some(value) = NORMALIZE.replacement(ch) {
                if value.len() != ch.len_utf8() || value.chars().count() != 1 {
                    if let Some(mut bytes) = result {
                        bytes.clear();
                        buffer.recycle(Cow::Owned(String::from_utf8(bytes).unwrap()));
                    }
                    return None;
                }
                // Even across blocks, no masked store below can touch
                // this scalar. Its lead is outside aligned and its
                // continuations cannot belong to a different lead.
                let output = result.get_or_insert_with(|| copy(text, buffer));
                output[pos..pos + value.len()].copy_from_slice(value.as_bytes());
            }
            pending &= pending - 1;
        }
        // Adding 32 flips payload bit five. For two-byte pairs this
        // may also increment the lead byte. A pair starting at lane
        // 63 leaves its continuation for lane zero of the next block.
        let plus = aligned & _mm512_cmpge_epu8_mask(b, _mm512_set1_epi8(-96));
        let flip = upper | (aligned << 1) | carry;
        carry = aligned >> 63;
        if plus | flip != 0 {
            let output = result.get_or_insert_with(|| copy(text, buffer));
            let add = _mm512_mask_add_epi8(a, plus, a, _mm512_set1_epi8(1));
            let row = _mm512_xor_si512(add, _mm512_maskz_set1_epi8(flip, 32));
            // SAFETY: the copy covers the whole source. Zero padding
            // cannot match an ASCII capital or a lead. Continuations,
            // including any carry, exist in the original valid string.
            unsafe {
                _mm512_mask_storeu_epi8(output.as_mut_ptr().add(offset).cast(), plus | flip, row);
            }
        }
        offset += 64;
    }
    Some(match result {
        None => Cow::Borrowed(text),
        // SAFETY: the only edits are ASCII lowercasing, complete
        // two-byte replacements confirmed by the generated tables,
        // and complete same-width scalar replacements.
        Some(bytes) => Cow::Owned(unsafe { String::from_utf8_unchecked(bytes) }),
    })
}
