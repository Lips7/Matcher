from pathlib import Path
from subprocess import check_output
p=Path('matcher_rs/src/search/dense.rs')
s=check_output(['git','show',f'HEAD:{p}'],text=True)
s=s.replace('    // FIRST callers always break at the first matching state.\n','').replace('fn scan<const FIRST: bool, B>', 'fn scan<B>').replace('fn scan_ordered<const FIRST: bool, B>','fn scan_ordered<B>').replace('scan::<FIRST, _>', 'scan').replace('scan_ordered::<true, _>','scan_ordered').replace('scan_ordered::<false, _>','scan_ordered').replace('scan::<true, _>','scan')
s=s.replace('            let rest = &bytes[start..];', '''            let rest = &bytes[start..];
            let mut cursor = self.cursor();
            let mut pos = start;''')
s=s.replace('''                // Settle an early hit before touching distant cache lines.
                if FIRST && let Some((state, end)) = self.probe(&rest[..16]) {
                    return visit(state, start + end);
                }
                if self.common_candidates(rest) {
                    return self.ordered(bytes, start, &mut visit);
                }''','''                // Let every visitor settle early, before sampling the rest.
                // The filtered scan can continue with this exact state.
                pos += 16;
                self.scan_contiguous(&bytes[..pos], start, &mut cursor, &mut visit)?;
                if self.common_candidates(rest) {
                    // Split lanes start at the root. Restore crossing prefixes
                    // while excluding every end already delivered above.
                    let from = pos.saturating_sub(self.max_pattern_len() - 1).max(start);
                    return self.ordered(bytes, from, &mut |state, end| {
                        if end > pos {
                            visit(state, end)?;
                        }
                        ControlFlow::Continue(())
                    });
                }''')
s=s.replace('B>(bytes, start, visit);','B>(bytes, pos, cursor, visit);')
s=s.replace('self.scan_contiguous(bytes, start, visit)', 'self.scan_contiguous(bytes, start, &mut self.cursor(), &mut visit)')
s=s.replace('''        start: usize,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut cursor = self.cursor();
        let mut pos = start;
        let mut resume = start;''','''        start: usize,
        mut cursor: Cursor<'_, GENERAL>,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut pos = start;
        let mut resume = start;''')
s=s.replace('''        start: usize,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut cursor = self.cursor();
        let mut pos = start;
        let (blocks, tail)''','''        start: usize,
        cursor: &mut Cursor<'_, GENERAL>,
        visit: &mut impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut pos = start;
        let (blocks, tail)''')
p.write_text(s)
for path in ('batch', 'lanes'):
    p=Path(f'matcher_rs/src/search/{path}.rs')
    p.write_bytes(check_output(['git','show',f'HEAD:{p}']))
