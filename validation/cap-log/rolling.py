from pathlib import Path
root=Path('matcher_rs/src')
p=root/'search/batch.rs'
s=p.read_text().replace('if ORDERED || CAP != 0 || dfa.max_pattern_len() > PROBE / WINDOWS', 'if ORDERED || CAP != 0')
a=s.index('    pub(crate) fn first<T')
s=s[:a]+'''    pub(crate) fn exists(&self, texts: &[&str], output: &mut [bool]) {
        self.scan::<false, 0>(texts, |_, id, _, _, _| {
            output[id] = true;
            true
        });
    }

'''+s[a:]
p.write_text(s)
p=root/'query/batch.rs'
s=p.read_text().replace('    batch.first(\n        texts,\n        output,\n        |_| true,','''    if !rules.vectorized() {return batch.exists(texts,output);}
    batch.first(
        texts,
        output,
        |_| true,''')
p.write_text(s)
p=root/'search/window.rs'
s=p.read_text().replace('    pub(crate) fn scan(\n','''    pub(crate) fn scan(
        &self, patterns: Patterns<'_>, text: &str, emit: impl FnMut(Hit) -> usize,
    ) -> Result<(),usize> {
        self.bounded(patterns, text, false, emit)
    }

    fn bounded(
''').replace('        mut emit: impl FnMut(Hit) -> usize,','        witness: bool,\n        mut emit: impl FnMut(Hit) -> usize,').replace('if until > at + 8 * STEP {','if until > at + if witness {2} else {8} * STEP {').replace('self.scan(patterns, text, |hit| {','self.bounded(patterns, text, any, |hit| {')
p.write_text(s)
p=root/'search/filter.rs'
s=p.read_text().replace('self.scan(patterns, text, ControlFlow::Break)', 'self.scan(patterns, text, false, ControlFlow::Break)').replace('self.scan(patterns, text, |hit|', 'self.scan(patterns, text, false, |hit|')
s=s.replace('    #[inline(never)]\n    fn tail','''    #[inline]
    pub(crate) fn any(&self, patterns: Patterns<'_>, text: &str) -> Option<usize> {
        match self.scan(patterns, text, true, |hit| ControlFlow::Break(hit.pattern)) {
            ControlFlow::Break(pattern) => Some(pattern),
            ControlFlow::Continue((start, _)) => self.index.plain_any(&text[start..]),
        }
    }

    #[inline(never)]
    fn tail''').replace('        mut hit: impl FnMut(Hit) -> ControlFlow<B>,','        witness: bool,\n        mut hit: impl FnMut(Hit) -> ControlFlow<B>,')
s=s.replace('                attempts += 1;', '                attempts = if witness { attempts.max(start) + 12 } else { attempts+1 };').replace('if attempts > 8 + start / 8 {', 'if attempts > (if witness {start+24} else {8 + start/8}) {')
p.write_text(s)
p=root/'query/literals/plain.rs'
p.write_text(p.read_text().replace('filter.first(self.patterns(), text).map(|h| h.pattern)','filter.any(self.patterns(), text)'))
