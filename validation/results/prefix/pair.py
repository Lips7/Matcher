from pathlib import Path
p=Path('matcher_rs/src/search/prefix.rs')
s=p.read_text()
s=s.replace('fn triple_starts(bytes: &[u8]) -> u64 {\n    let word = u64::from_le_bytes(bytes[..8].try_into().unwrap());\n    let x = (word ^ 0xe0e0_e0e0_e0e0_e0e0) & 0xf0f0_f0f0_f0f0_f0f0;', '''fn pair_starts(bytes: &[u8]) -> u64 {
    // Every indexed term begins with two three-byte scalars.
    let word = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let next = u64::from_le_bytes(bytes[3..11].try_into().unwrap());
    let x = ((word ^ 0xe0e0_e0e0_e0e0_e0e0) | (next ^ 0xe0e0_e0e0_e0e0_e0e0)) & 0xf0f0_f0f0_f0f0_f0f0;''').replace('let mut mask = triple_starts','let mut mask = pair_starts')
s=s.replace('if bytes[pos] >> 4 == 14 {','if bytes[pos] >> 4 == 14 && bytes[pos+3] >> 4 == 14 {')
p.write_text(s)
