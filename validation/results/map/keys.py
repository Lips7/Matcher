from pathlib import Path
p=Path('matcher_rs/src/views/mapping/mod.rs')
s=p.read_text()
i=s.index('    untested(text, bits)\n        .chars()')
j=s.index('\n}',i)
s=s[:i]+'''    let text = untested(text, bits);
    let mut rest = text;
    if bits & ASCII_STAGES.bits() == 0 {
        // For transforms that leave all ASCII untouched, only 11xxxxxx
        // bytes can begin a key. Decode across word boundaries in the
        // original string, then skip any already visited continuation.
        let mut offset = 0;
        for bytes in text.as_bytes().as_chunks::<8>().0 {
            let word = u64::from_le_bytes(*bytes);
            let mut leads = word & (word << 1) & 0x8080_8080_8080_8080;
            while leads != 0 {
                let i = offset + leads.trailing_zeros() as usize / 8;
                if scalar_mask(text[i..].chars().next().unwrap()) & bits != 0 {
                    return true;
                }
                leads &= leads - 1;
            }
            offset += 8;
        }
        rest = &text[text.ceil_char_boundary(offset)..];
    }
    rest.chars().any(|ch| scalar_mask(ch) & bits != 0)'''+s[j:]
p.write_text(s)
