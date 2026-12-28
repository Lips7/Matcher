from pathlib import Path
def change(file,*rules):
    p=Path(file)
    s=p.read_text()
    for a,b in rules:
        assert a in s,a
        s=s.replace(a,b)
    p.write_text(s)
D='matcher_rs/src/search/'
T='matcher_rs/tests/unit/search/'
change(D+'simd/mod.rs', ('// Default pair hash. NEON can multiply-add directly. SSSE3, VBMI and','''// VBMI uses x - 2*y. Doubling bytes directly avoids widening
// multiplication and leaves room for a sixth independent pair.
pub(super) const VBMI_MULTIPLIER: u8 = (-2i8) as u8;

// Default pair hash. NEON can multiply-add directly. SSSE3 and'''), ('    const EXTRA_PAIR: bool = false;\n',''), ('    fn member(self, other: Self, table: &Table) -> Self;', '''    fn member(self, other: Self, table: &Table) -> Self;
    const EXTRA_PAIR: bool = Self::LANES == 64;'''))
change(D+'simd/x86.rs',('Width::Vbmi => (-2i8) as u8,','Width::Vbmi => super::VBMI_MULTIPLIER,'), ('                const EXTRA_PAIR: bool = $lanes == 64;\n',''))
change(D+'simd/scalar.rs',('MUL == (-2i8) as u8','MUL == super::VBMI_MULTIPLIER'))
change(T+'simd.rs',('        (64, _) =>', '''        (64, super::VBMI_MULTIPLIER) => scan::<Scalar<64, { super::VBMI_MULTIPLIER }>, _, _>(probe, covered, collect),
        (64, _) =>'''))
change(D+'window/pairs.rs',('for all five tables','for every table'),('''    let extended = multiplier == (-2i8) as u8;
    // Bit zero represents triples. Accept every fourth byte in that
    // bucket without weakening either test for the longer words.

    let triples = !extended || entries.iter().any(|e| e.len == 3);
    if triples {''','''    let extended = multiplier == simd::VBMI_MULTIPLIER;
    let columns = if extended { 6 } else { 5 };
    // Accept every fourth byte for triples. When using six tests,
    // reclaim bit zero if all anchors need the fourth byte.
    let reserved = !extended || entries.iter().any(|e| e.len == 3);
    if reserved {'''),('''            if free == 0 {
                free = !u8::from(triples);
            }''','''            // Assign one word per bucket each round. Reusing cells
            // keeps masks sparse without scoring each bucket separately.
            if free == 0 {
                free = !u8::from(reserved);
            }'''),('the product of the five column','the product of column'), ('masks[..if extended { 6 } else { 5 }]','masks[..columns]'),('.pow(if extended { 6 } else { 5 })','.pow(columns as u32)'))
