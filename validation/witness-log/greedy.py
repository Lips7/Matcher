from pathlib import Path
p=Path('matcher_rs/src/search/window/pairs.rs')
s=p.read_text()
s=s[:s.index('    masks[3..].fill')] + '''
    let triples = entries.iter().any(|e| e.len == 3);
    if triples {
        masks[3..].fill([1; 64]);
    }
    let mut densities = [[0u32; 5]; 8];
    for entry in entries {
        let [a, b, c, d] = entry.bytes.to_le_bytes();
        let hashes = [(a, b), (b, c), (c, a), (c, d), (d, b)].map(|(x,y)| {
            usize::from(x.wrapping_add(y.wrapping_mul(multiplier))) & (rows - 1)
        });
        let bucket = if entry.len == 3 {
            0
        } else {
            (usize::from(triples)..8).min_by_key(|&k| {
                let mut old = 1u32;
                let mut new = 1u32;
                for i in 0..5 {
                    let density = densities[k][i];
                    old *= density;
                    new *= density + u32::from(masks[i][hashes[i]] & (1 << k) == 0);
                }
                new - old
            }).unwrap()
        };
        let bit = 1 << bucket;
        for i in 0..5 {
            let cell = &mut masks[i][hashes[i]];
            densities[bucket][i] += u32::from(*cell & bit == 0);
            *cell |= bit;
        }
    }
''' + s[s.index('    // Under uniform'):]
p.write_text(s)
