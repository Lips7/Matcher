from pathlib import Path
def change(file, *rules):
    p=Path('matcher_rs/src/search')/file
    s=p.read_text()
    for a,b in rules:
        assert a in s,a
        s=s.replace(a,b)
    p.write_text(s)
change('simd/mod.rs',('type Pairs = [Table; 5]','type Pairs = [Table; 6]'), ('const LANES: usize;', 'const LANES: usize;\n    const EXTRA_PAIR: bool = false;'),('left.and(right).and(d.pair(b, &self[4]))','''let candidates = left.and(right).and(d.pair(b, &self[4]));
        if V::EXTRA_PAIR {
            candidates.and(d.pair(a, &self[5]))
        } else {
            candidates
        }'''))
change('simd/x86.rs',('const LANES: usize = $lanes;','const LANES: usize = $lanes;\n                const EXTRA_PAIR: bool = $lanes == 64;'))
change('simd/scalar.rs',('const LANES: usize = 1;','const LANES: usize = 1;\n    const EXTRA_PAIR: bool = MUL == (-2i8) as u8;'))
change('window/pairs.rs', ('let mut masks = [[0u8; 64]; 5];','let mut masks = [[0u8; 64]; 6];\n    let extended = multiplier == (-2i8) as u8;'), ('rows < 64','!extended'), (',(d,b)]',',(d,b),(d,a)]'), ('cost += masks\n','cost += masks[..if extended { 6 } else { 5 }]\n'), ('.pow(5)', '.pow(if extended { 6 } else { 5 })'))
