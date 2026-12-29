from pathlib import Path
p=Path('matcher_rs/src/views/mapping/mod.rs')
s=p.read_text()
i=s.index('pub(super) fn changed_suffix(')
s=s[:i]+'''// For three-byte scalars the payloads are A (4), B (6) and C (6).
// Multiplication places C, B and A at bit 16, 22 and 28. Two more
// bits from C wrap into A's field, a reversible addition since the
// low six bits of the index still hold C. Low products cannot carry.
const fn triple_index(word: u32) -> usize {
    ((word & 0x003f_3f0f).wrapping_mul(0x1000_4001) >> 16) as usize
}

static TRIPLE_MASK: [u16; 65536] = {
    let mut out = [0; 65536];
    let mut n = 0;
    while n < 65536 {
        let code = n as u32;
        let word = (code >> 12) | (((code >> 6) & 63) << 8) | ((code & 63) << 16);
        out[triple_index(word)] = u16::from_le_bytes(SCALAR_MASK[n]);
        n += 1;
    }
    out
};

// Once leaders are dense, check independent groups in parallel. A
// possible edit always re-enters the ordered walk at the group's start.
#[inline(never)]
fn dense_suffix(mut rest: &str, bits: u16) -> Option<&str> {
    while let Some(bytes) = rest.as_bytes().first_chunk::<10>() {
        let word = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        if word & 0x00f0_0000_f000_00f0 == 0x00e0_0000_e000_00e0 {
            let mask = |i: usize| {
                let quad = u32::from_le_bytes(bytes[i..i+4].try_into().unwrap());
                TRIPLE_MASK[triple_index(quad)]
            };
            if (mask(0) | mask(3) | mask(6)) & bits == 0 {
                rest = &rest[9..];
                continue;
            }
        } else if word & 0x00e0_00e0_00e0_00e0 == 0x00c0_00c0_00c0_00c0 {
            let mask = |i: usize| {
                let code = (usize::from(bytes[i] & 31) << 6) | usize::from(bytes[i+1] & 63);
                u16::from_le_bytes(SCALAR_MASK[code])
            };
            if (mask(0) | mask(2) | mask(4) | mask(6)) & bits == 0 {
                rest = &rest[8..];
                continue;
            }
        }
        let mut chars = rest.chars();
        if scalar_mask(chars.next()?) & bits != 0 {
            return Some(rest);
        }
        rest = chars.as_str();
    }
    let at = rest.find(|c| scalar_mask(c) & bits != 0)?;
    Some(&rest[at..])
}

'''+s[i:]
s=s.replace('''if !leads.is_power_of_two() {
                    break;''','''if !leads.is_power_of_two() {
                    return dense_suffix(&text[text.ceil_char_boundary(offset)..], bits);''',1)
p.write_text(s)
p=Path('matcher_rs/tests/unit/views/mapping.rs')
p.write_text(p.read_text()+'''
#[test]
fn dense_blocks_check_all_payloads_and_find_the_first_edit() {
    let mut seen = vec![false; 65536];
    for i in 0u32..65536 {
        let raw = [0xe0 | (i >> 12) as u8, 0x80 | ((i >> 6) & 63) as u8, 0x80 | (i & 63) as u8, 0xff];
        let key = triple_index(u32::from_le_bytes(raw));
        assert!(!seen[key]);
        seen[key] = true;
        assert_eq!(TRIPLE_MASK[key], u16::from_le_bytes(SCALAR_MASK[i as usize]));
    }
    for sample in ["ΘαßБëðβλ", "标点和かなＡＢ", "ab𐤂üᵢ桐中β", "一二三四五六𐤂ß", "weave"] {
        let s = sample.repeat(19);
        for (i,_) in s.char_indices().take(20) {
            let text=&s[i..];
            for bits in (0..16).map(|i| 1u16<<i).chain([0x9b0d,0x7c00,0xffff,0]) {
                let expected = text.find(|c| scalar_mask(c) & bits != 0).map(|n| &text[n..]);
                assert_eq!(dense_suffix(text, bits), expected);
                assert_eq!(changed_suffix(text, bits), expected);
            }
        }
    }
}
''')
