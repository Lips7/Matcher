from pathlib import Path
p=Path("matcher_rs/src/views/mapping/prefix.rs")
s=p.read_text()
a=s.index("    let mut base = 0;")
b=s.index("        if pending.count_ones()",a)
s=s[:a]+'''    let Some(last) = text.len().checked_sub(N) else {
        return 0;
    };
    // Overlap the last full block. Starts before base were already
    // checked, including any lead crossing the previous cut.
    let mut base = 0;
    while base < text.len() - 1 {
        let at = base.min(last);
        let block = text.as_bytes()[at..].first_chunk::<N>().unwrap();
        let mut pending = candidates(block) & (u64::MAX << (base - at));
'''+s[b:]
s=s.replace("let start = base + pending.", "let start = at + pending.").replace("        base += N - 1;","        base = at + (N - 1);")
p.write_text(s)
p=Path("matcher_rs/src/views/mapping/mod.rs")
p.write_text(p.read_text().replace("text.len() >= 128 && _bits.is_power_of_two()", "text.len() >= 65 && _bits.is_power_of_two()"))
