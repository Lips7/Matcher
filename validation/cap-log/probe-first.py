from pathlib import Path
d=Path('matcher_rs/src')
p=d/'search/first.rs'
s=p.read_text().replace('    #[inline]\n    pub(crate) fn plain_any', '''    // Before entering a vector scan, give early witnesses the same
    // short probe as the interleaved and independent DFA paths.
    #[inline]
    pub(crate) fn probe_any(&self, text: &str) -> Option<usize> {
        let dfa = self.dfa()?;
        let (state, _) = dfa.probe(&text.as_bytes()[..text.len().min(16)])?;
        Some(dfa.longest(state))
    }

    #[inline]
    pub(crate) fn plain_any''')
p.write_text(s)
p=d/'search/filter.rs'
s=p.read_text()
a=s.index('            if let Some(dfa) = self.index.dfa()')
b=s.index('        }\n        self.any_tail',a)
s=s[:a]+'''            if let Some(id) = self.index.probe_any(text) {
                return Some(id);
            }
'''+s[b:]
p.write_text(s)
p=d/'query/literals/plain.rs'
s=p.read_text().replace('''        let text = match self.window_first(text, WindowGoal::Any)''','''        if !PROBED && text.len() >= crate::search::MIN_BLOCK_BYTES
            && let PlainIndex::Search { index, .. } = &self.scan
            && self.vectorized()
            && let Some(id) = index.probe_any(text)
        {
            return Some(id);
        }
        let text = match self.window_first(text, WindowGoal::Any)''')
p.write_text(s)
