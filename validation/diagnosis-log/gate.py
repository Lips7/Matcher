from pathlib import Path
p=Path("matcher_rs/src/search/dense.rs")
s=p.read_text()
s=s.replace('fn scan<B>(', 'fn scan<const FIRST: bool, B>(').replace('fn scan_ordered<B>(', 'fn scan_ordered<const FIRST: bool, B>(')
s=s.replace('self.scan(bytes, start, visit)', 'self.scan::<FIRST, _>(bytes, start, visit)').replace('.scan_ordered(bytes, start, |s, end| ControlFlow::Break', '.scan_ordered::<true, _>(bytes, start, |s, end| ControlFlow::Break').replace('self.scan(bytes, start, |s, end|', 'self.scan::<true, _>(bytes, start, |s, end|').replace('self.scan_ordered(bytes, start, |s, end|','self.scan_ordered::<false, _>(bytes, start, |s, end|')
s=s.replace('            if GENERAL || self.rewind != 0 {','''            let rest = &bytes[start..];
            if !GENERAL && rest.len() >= 128 && self.max_pattern_len() <= rest.len()/8
                && self.candidate(&rest[..8]).is_some()
            {
                let mut visit = visit;
                if FIRST && let Some((s,end)) = self.probe(&rest[..16]) {
                    return visit(s,start+end);
                }
                if self.common_candidates(rest) {
                    return self.ordered(bytes, start, &mut visit);
                }
                return if self.rewind != 0 {
                    self.scan_candidates::<true, B>(bytes, start, visit)
                } else {
                    self.scan_candidates::<false, B>(bytes, start, visit)
                };
            }
            if GENERAL || self.rewind != 0 {''')
s=s.replace('    // First-byte filters never rewind.', '''    #[inline(never)]
    fn common_candidates(&self, text: &[u8]) -> bool {
        let width = text.len() / 4;
        (1..4).all(|i| self.candidate(&text[i*width..i*width+8]).is_some())
    }

    // First-byte filters never rewind.''')
s=s.replace('        visit: impl FnMut(State, usize) -> ControlFlow<B>,\n    ) -> ControlFlow<B> {\n        // Short slices','        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,\n    ) -> ControlFlow<B> {\n        // Short slices')
a=s.index('                let mut visit = visit;')
b=s.index('                return if self.rewind',a)
c=s.index('            }\n            if GENERAL',b)
s=s[:a]+s[a:b].replace("                let mut visit = visit;\n","")+s[c:]
p.write_text(s)
