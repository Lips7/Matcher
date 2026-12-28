
#[test]
fn vector_witness_preserves_every_anchor_and_the_last_triple() {
    use super::Windows;
    use crate::search::Patterns;
    if crate::search::simd::Backend::detect().is_none() {
        return;
    }
    // Exercise rounds of bucket assignments with and without a reserved
    // triple bit. Check every possible lane and the final scalar tail.
    for triples in [false, true] {
        let mut words: Vec<String> = (0..32u32)
            .map(|i| format!("key{:08x}", i.wrapping_mul(0x9e37_79b9)))
            .collect();
        if triples {
            words.push("界".into());
        }
        let mut text = String::new();
        let ends: Vec<_> = words.iter().map(|word| {
            text.push_str(word);
            text.len() as u32
        }).collect();
        let patterns = Patterns { text: &text, ends: &ends };
        let words: Vec<_> = words.iter().map(String::as_str).collect();
        let w = Windows::build(&words, None).unwrap();
        assert!(w.vectorized());
        for (i, word) in words.iter().enumerate() {
            for n in 0..64 {
                let input = format!("{}{word}{}", "_".repeat(64+n), "_".repeat(64-n));
                assert_eq!(w.any(patterns,&input),Ok(Some(i)));
                let tail = format!("{}{word}", "_".repeat(64+n));
                assert_eq!(w.any(patterns,&tail),Ok(Some(i)));
            }
        }
    }
}
