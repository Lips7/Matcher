from pathlib import Path
p=Path('matcher_rs/src/search/window/pairs.rs')
s=p.read_text()
s=s[:s.index('    let mut densities')] + '''
    let mut free = 0u8;
    for entry in entries {
        let [a, b, c, d] = entry.bytes.to_le_bytes();
        let hashes = [(a,b),(b,c),(c,a),(c,d),(d,b),(d,a)].map(|(x,y)| {
            usize::from(x.wrapping_add(y.wrapping_mul(multiplier))) & (rows - 1)
        });
        let bit = if entry.len == 3 {
            1
        } else {
            if free == 0 {
                free = !u8::from(triples);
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
''' + s[s.index('    // Under uniform'):]
p.write_text(s)
