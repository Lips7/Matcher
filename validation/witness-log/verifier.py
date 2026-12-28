from pathlib import Path
p=Path('matcher_rs/src/search/window.rs')
s=p.read_text()
a=s.index('                let id = e.pattern as usize;')
b=s.index('            }\n            Ok(())',a)
method = 'impl Entry {\n    #[inline(always)]\n    fn verify(&self, patterns: Patterns<\'_>, bytes: &[u8], pos: usize, x: u32) -> Option<Hit> {\n'+s[a:b].replace('e.','self.').replace('continue;','return None;').replace('*limit = emit(Hit::new(start, start + len, id));','Some(Hit::new(start, start + len, id))')+'    }\n}\n\n'
s=s[:a]+'''                if let Some(hit) = e.verify(patterns, bytes, pos, x) {
                    *limit = emit(hit);
                }
'''+s[b:]
s=s.replace('impl Windows {',method+'impl Windows {',1)
a=s.index('    // A competing anchor')
s=s[:a]+'''
    #[inline(never)]
    pub(crate) fn any(&self, patterns: Patterns<'_>, text: &str) -> Result<Option<usize>, usize> {
        use std::ops::ControlFlow;
        let bytes = text.as_bytes();
        if let Some(pairs) = &self.pairs && bytes.len() >= 67 {
            let mut until = 0;
            let scan = pairs.backend.scan(&pairs.tables,bytes, |pos, _| {
                let x = load(&bytes[pos..]);
                let bucket = self.bucket(x);
                until = until.max(pos) + 12 * bucket.len().max(1);
                if until > pos + 24 {
                    return ControlFlow::Break(Err(text.ceil_char_boundary(pos.saturating_sub(self.max_offset))));
                }
                for e in bucket {
                    if let Some(hit) = e.verify(patterns, bytes, pos, x) {
                        return ControlFlow::Break(Ok(Some(hit.pattern)));
                    }
                }
                ControlFlow::Continue(())
            });
            match scan {
                ControlFlow::Break(result) => return result,
                ControlFlow::Continue(pos) => {
                    if pos+3 == bytes.len() {
                        let x = load_three(&bytes[pos..]);
                        for e in self.bucket(x) {
                            if e.len == 3 && x == e.bytes {return Ok(Some(e.pattern as usize));}
                        }
                    }
                    return Ok(None);
                }
            }
        }
        self.first(patterns, text, true).map(|hit|hit.map(|h|h.pattern))
    }

'''+s[a:]
p.write_text(s)
p=Path('matcher_rs/src/query/literals/plain.rs')
s=p.read_text().replace('match self.window_first(text, WindowGoal::Any) {\n            Ok(hit) => return hit.map(|h| h.pattern),','match self.windows(text,WindowGoal::Any).ok_or(0).and_then(|w| w.any(self.patterns(),text)) {\n            Ok(hit) => return hit,')
p.write_text(s)
