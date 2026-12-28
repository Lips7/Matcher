//! Reject a full vector of anchor positions before touching the bucket table.
use super::{super::simd, Entry};

pub(super) struct Masks {
    pub(super) backend: simd::Backend,
    pub(super) tables: simd::Pairs,
}

pub(super) fn backend(len: usize) -> Option<simd::Backend> {
    // Each extra row buys the same occupancy budget for every table.
    // Avoid building a window index for obviously oversized dictionaries.
    if !(17..=192).contains(&len) {
        return None;
    }
    let backend = simd::Backend::detect()?;
    (len <= 3 * backend.rows()).then_some(backend)
}

pub(super) fn build(entries: &[Entry], backend: simd::Backend) -> Option<Box<Masks>> {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if let Some(slim) = backend.slim()
        && entries.len() <= 3 * slim.rows()
        && let Some(masks) = try_build(entries, slim)
    {
        return Some(masks);
    }
    try_build(entries, backend)
}

fn try_build(entries: &[Entry], backend: simd::Backend) -> Option<Box<Masks>> {
    let rows = backend.rows();
    let multiplier = backend.multiplier();
    let mut masks = [[0u8; 64]; 6];
    let extended = multiplier == simd::VBMI_MULTIPLIER;
    let columns = if extended { 6 } else { 5 };
    // Accept every fourth byte for triples. When using six tests,
    // reclaim bit zero if all anchors need the fourth byte.
    let reserved = !extended || entries.iter().any(|e| e.len == 3);
    if reserved {
        masks[3..].fill([1; 64]);
    }

    let mut free = 0u8;
    for entry in entries {
        let [a, b, c, d] = entry.bytes.to_le_bytes();
        let hashes = [(a, b), (b, c), (c, a), (c, d), (d, b), (d, a)]
            .map(|(x, y)| usize::from(x.wrapping_add(y.wrapping_mul(multiplier))) & (rows - 1));
        let bit = if entry.len == 3 {
            1
        } else if !extended {
            1 << (1 + entry.pattern % 7)
        } else {
            // Assign one word per bucket each round. Reusing cells
            // keeps masks sparse without scoring each bucket separately.
            if free == 0 {
                free = !u8::from(reserved);
            }
            let mut once = 0;
            let mut twice = 0;
            for (table, i) in masks.iter().zip(hashes) {
                twice |= once & table[i];
                once |= table[i];
            }
            let mut best = free;
            for available in [once, twice] {
                if available & free != 0 {
                    best = available & free;
                }
            }
            let selected = best & best.wrapping_neg();
            free ^= selected;
            selected
        };
        for (table, i) in masks.iter_mut().zip(hashes) {
            table[i] |= bit;
        }
    }
    // Under uniform independent lookups the product of column
    // densities estimates surviving buckets. Avoid spending a scalar
    // verification per vector. Runtime accounting handles skewed inputs.
    let mut cost = 0u64;
    for bit in 0..8 {
        cost += masks[..columns]
            .iter()
            .map(|table| {
                table[..rows]
                    .iter()
                    .filter(|&&v| v & (1 << bit) != 0)
                    .count() as u64
            })
            .product::<u64>();
    }
    (cost < (rows as u64).pow(columns as u32) / 48).then(|| {
        Box::new(Masks {
            backend,
            tables: masks,
        })
    })
}
