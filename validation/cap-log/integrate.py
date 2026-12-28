from pathlib import Path
d=Path('matcher_rs/src')
p=d/'search/batch.rs'
s=p.read_text().replace('const MIN_VECTOR: usize = 2 * super::MAX_OVERLAP_PATTERN;','''// Allow two full 64-byte blocks before paying for a second pass. Short
// rows always finish in the interleaved loop, even in a mixed batch.
const MIN_VECTOR_ROW: usize = 128;
const PREFIX: usize = 16;
const FULL: usize = 0;''')
s=s.replace('        const PREFIX: usize = 16;\n','').replace('MIN_VECTOR\n','MIN_VECTOR_ROW\n').replace('MIN_VECTOR {','MIN_VECTOR_ROW {').replace('CAP == 0','CAP == FULL').replace('CAP != 0','CAP != FULL').replace('true, 0>','true, FULL>').replace('false, 0>', 'false, FULL>')
s=s.replace('    pub(crate) fn first<T: Default', '''    // A vector index can finish each unresolved long row independently.
    // The caller initializes the output to false or None, so a witness
    // (including rule zero) always changes the default. Do not allocate a
    // second list of live rows.
    pub(crate) fn first<T: Default''')
s=s.replace('            let start = PREFIX','''            // Keep every possible crossing start. The DFA prefix is byte
            // based and can end inside a scalar. Only a UTF-8 boundary
            // can begin a packed literal.
            let start = PREFIX''')
p.write_text(s)
p=d/'query/batch.rs'
s=p.read_text().replace('rules.vectorized().then_some(|s: &str| rules.any_pattern(s)),','Some(|s: &str| rules.any_pattern(s)),',1)
p.write_text(s)
p=d/'compiler/plain.rs'
s=p.read_text().replace('''        // Any witness can race six lanes. Ordered and exhaustive queries
        // benefit from selective anchors even when the text is long.''','''        // Vector anchors can reject long runs even for a witness. A
        // scalar probe competes with independent DFA lanes instead.''')
p.write_text(s)
p=d/'search/window.rs'
s=p.read_text().replace('''            const STEP: usize = 12;
            let mut until''','''            const STEP: usize = 12;
            // A witness can switch to parallel DFA lanes as soon as
            // candidates cluster. Ordered queries allow more slack.
            let slack = if witness { 2 } else { 8 } * STEP;
            let mut until''').replace('                // Eight probes of slack, then one per twelve input bytes.\n','').replace('if until > at + if witness { 1 } else { 8 } * STEP {','if until > at + slack {')
p.write_text(s)
p=d/'search/filter.rs'
s=p.read_text().replace('            // Budget two verifications per 16 bytes, plus eight at startup.','''            // For witnesses, charge twelve bytes to each false candidate
            // and fall back after two outstanding checks. The ordered
            // fallback costs more and earns credit across the full scan.''').replace('if witness { start + 12 }','if witness { start + 24 }')
p.write_text(s)
p=d/'../tests/unit/search/simd.rs'
s=p.read_text().replace('''    assert!(tail <= bytes.len() && bytes.len() - tail < 64 + P::EXTRA);''','''    assert!(tail <= bytes.len() && bytes.len() - tail < 64 + P::EXTRA);
    if tail != 0 {
        assert_eq!(tail + P::EXTRA, bytes.len());
    }''')
p.write_text(s)
