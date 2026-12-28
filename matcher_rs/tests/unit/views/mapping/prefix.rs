use super::super::{SCALAR_MASK, scalar_mask};
use super::{Table, avx2};

#[test]
fn avx2_stops_on_every_mapped_key() {
    if !std::is_x86_feature_detected!("avx2") {
        return;
    }
    const TABLES: &[Table] = include_bytes!(concat!(env!("OUT_DIR"), "/transform_prefix.bin"))
        .as_chunks::<256>()
        .0;
    let mut text = String::with_capacity(320);
    // U+10FFFF and its lead byte are inert. At most three ASCII bytes
    // for alignment keep DELETE below the dense-block cutoff.
    assert_eq!(scalar_mask(char::MAX), 0);
    assert!(TABLES.iter().all(|table| table[0xf4] == 0));
    for (code, &mask) in SCALAR_MASK.iter().enumerate() {
        let mut keys = u16::from_le_bytes(mask);
        if keys == 0 {
            continue;
        }
        let at = code % 128;
        let ch = char::from_u32(code as u32).unwrap();
        text.clear();
        text.extend(std::iter::repeat_n(char::MAX, at / 4));
        text.push_str(&"aaa"[..at % 4]);
        text.push(ch);
        text.extend(std::iter::repeat_n(char::MAX, 40));
        while keys != 0 {
            let index = keys.trailing_zeros() as usize;
            let bit = 1 << index;
            // SAFETY: AVX2 was detected above.
            let start = unsafe { avx2(&text, bit, &TABLES[index]) };
            assert_eq!(start, at, "{ch:?} bit {bit}");
            keys &= keys - 1;
        }
    }
}
