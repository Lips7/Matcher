from pathlib import Path
p=Path('matcher_rs/src/search/batch.rs')
s=p.read_text()
a=s.index('            let len = if ORDERED')
b=s.index('            let mut pos',a)
s=s[:a]+'''            let len = if ORDERED || CAP != 0 {len} else {len.min(PROBE)};
'''+s[b:]
s=s.replace('finish: Option<impl Fn(&str) -> Option<usize>>','finish: Option<impl Fn(&str) -> Result<Option<usize>, ()>>')
s=s.replace('''                    && let Some(pattern) = finish(&text[text.ceil_char_boundary(start)..])
                {
                    *value = result(pattern);
                }''','''                {
                    let tail=&text[text.ceil_char_boundary(start)..];
                    let hit = finish(tail).unwrap_or_else(|_| self.dfa.witness_id(tail.as_bytes()));
                    if let Some(pattern) = hit { *value = result(pattern); }
                }''')
p.write_text(s)
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('    fn race<const N: usize>', '''    #[inline(never)]
    pub(super) fn witness_id(&self, bytes:&[u8])->Option<usize> {
        self.race::<LANES>(bytes, 0).map(|(state,_)|self.longest(state))
    }

    fn race<const N: usize>''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/plain.rs')
s=p.read_text().replace('    pub(crate) fn vectorized(&self)', '''    pub(crate) fn clear(&self, text:&str) -> bool {
        let bytes=&text.as_bytes()[..text.len().min(96)];
        match &self.scan {
            PlainIndex::Small(f) => f.clear_vector_blocks(bytes),
            _ => self.windows.as_ref().is_some_and(|w| w.clear_vector_blocks(bytes))
        }
    }

    pub(crate) fn vectorized(&self)''')
p.write_text(s)
p=Path('matcher_rs/src/query/batch.rs')
s=p.read_text().replace('rules.vectorized().then_some(|s: &str| rules.any_pattern(s))','rules.vectorized().then_some(|s: &str| if s.len() >= 96 && !rules.clear(s) {Err(())} else {Ok(rules.any_pattern(s))})')
p.write_text(s)
