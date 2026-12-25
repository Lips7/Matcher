//! Reject a full vector of anchor positions before touching the bucket table.
use super::{super::simd, Entry};

pub(super) struct Masks {
    pub(super) backend: simd::Backend,
    pub(super) tables: simd::Pairs,
}

pub(super) fn backend(len: usize) -> Option<simd::Backend> {
    // Each extra row buys the same occupancy budget for all five tables.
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
    let mut masks = [[0u8; 64]; 5];
    // Bit zero represents triples. Accept every fourth byte in that
    // bucket without weakening either test for the longer words.
    masks[3..].fill([1; 64]);
    for entry in entries {
        let [a, b, c, d] = entry.bytes.to_le_bytes();
        let bucket = if entry.len == 3 {
            0
        } else {
            1 + entry.pattern % 7
        };
        let bit = 1 << bucket;
        for (table, (x, y)) in masks
            .iter_mut()
            .zip([(a, b), (b, c), (c, a), (c, d), (d, b)])
        {
            table[usize::from(x.wrapping_add(y.wrapping_mul(multiplier))) & (rows - 1)] |= bit;
        }
    }
    // Under uniform independent lookups the product of the five column
    // densities estimates surviving buckets. Avoid spending a scalar
    // verification per vector. Runtime accounting handles skewed inputs.
    let mut cost = 0u64;
    for bit in 0..8 {
        cost += masks
            .iter()
            .map(|table| {
                table[..rows]
                    .iter()
                    .filter(|&&v| v & (1 << bit) != 0)
                    .count() as u64
            })
            .product::<u64>();
    }
    (cost < (rows as u64).pow(5) / 48).then(|| {
        Box::new(Masks {
            backend,
            tables: masks,
        })
    })
}
