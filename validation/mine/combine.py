from pathlib import Path
p = Path("matcher_rs/src/search/start.rs")
s = p.read_text()
pos = s.index("// All patterns start with a non-ASCII")
s = s[:pos]+"""// Use the same block size as ascii_prefix. A short ASCII label or
// punctuation before the first non-ASCII word should not hide a useful
// vector scan. On short rows leave the ASCII check to the DFA.
#[inline]
pub(super) fn non_ascii_near_start(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.first().is_some_and(|b| !b.is_ascii())
        || bytes.first_chunk::<64>().is_some_and(|block| !block.is_ascii())
}

"""+s[pos:]
p.write_text(s)
p = Path("matcher_rs/src/search/window.rs")
s = p.read_text().replace('text.as_bytes().first().is_none_or(u8::is_ascii)', '!super::start::non_ascii_near_start(text)')
s=s.replace('        // Split dictionaries can always use scalar windows. A selective\n        // byte search or single-word ID bitmap is only worth replacing\n        // when the vector filter can reject most positions.', '''        // Dictionaries without an ASCII word compete with a cheap start
        // test. Require vector anchors for these, selective byte searches
        // and single-word ID bitmaps. Keep the usual density checks.''')
s=s.replace('        // Leave ASCII prefixes to the DFA, which can skip them and\n        // reject entirely ASCII input without repeating the search.', '        // Let the DFA skip long ASCII prefixes in whole blocks.')
p.write_text(s)
p = Path("matcher_rs/src/search/batch.rs")
s=p.read_text().replace('s.len() >= MIN_VECTOR_ROW && !s.as_bytes()[0].is_ascii()', 's.len() >= MIN_VECTOR_ROW && super::start::non_ascii_near_start(s)')
p.write_text(s)
p=Path("matcher_rs/tests/unit/search/batch.rs")
s=p.read_text().replace('    assert!(batch.vector_rows(&[&late, &prefix]));','''    assert!(batch.vector_rows(&[&late, &prefix]));
    let labelled = format!("2026-01-01 {prefix}");
    assert!(batch.vector_rows(&[&ascii, &labelled]));''')
p.write_text(s)
p=Path("DESIGN.md")
s=p.read_text().replace('AVX2 tries 16 rows first for up to 48 literals.', '''Dictionaries with no ASCII words can use the same vector anchors. They
still have to pass the mask and bucket density checks. If every literal
shares a UTF-8 lead byte, a vector-only plan limits the dictionary to one
word per table row on average. A long ASCII prefix still favors skipping
whole blocks with the DFA. For batches whose patterns all begin outside
ASCII, the capped witness scan is only useful when a long row has nearby
non-ASCII input. Otherwise the full DFA can reject ASCII rows directly.

AVX2 tries 16 rows first for up to 48 literals.''')
p.write_text(s)
