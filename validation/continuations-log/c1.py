from pathlib import Path
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text()
s=s.replace('    table: &\'a Table<GENERAL>,','    pub(super) table: &\'a Table<GENERAL>,')
s=s.replace('    // FIRST callers always break at the first matching state.\n','').replace('fn scan<const FIRST: bool, B>', 'fn scan<B>').replace('fn scan_ordered<const FIRST: bool, B>','fn scan_ordered<B>').replace('scan::<FIRST, _>', 'scan').replace('scan_ordered::<true, _>','scan_ordered').replace('scan_ordered::<false, _>','scan_ordered').replace('scan::<true, _>','scan')
s=s.replace('            let rest = &bytes[start..];', '''            let rest = &bytes[start..];
            let mut cursor = self.cursor();
            let mut start = start;''')
s=s.replace('''                // Settle an early hit before touching distant cache lines.
                if FIRST && let Some((state, end)) = self.probe(&rest[..16]) {
                    return visit(state, start + end);
                }
                if self.common_candidates(rest) {
                    return self.ordered(bytes, start, &mut visit);
                }''','''                // Give every visitor a chance to finish before looking
                // farther afield. Both scans inherit the live prefix,
                // including partial matches crossing this boundary.
                for &b in &rest[..16] {
                    let state = cursor.advance(b);
                    start += 1;
                    if self.is_match(state) {
                        visit(state, start)?;
                    }
                }
                if self.common_candidates(rest) {
                    return cursor.ordered(bytes, start, &mut visit);
                }''')
s=s.replace('B>(bytes, start, visit);','B>(bytes, start, cursor, visit);')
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
s=s.replace('self.ordered(bytes, start, &mut visit)','self.cursor().ordered(bytes, start, &mut visit)')
p.write_text(s)
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('dense::{State, Table}', 'dense::{Cursor, State, Table}')
for arg in ['dfa','self.dfa','self']:
    s=s.replace('_>('+arg+', ', '_>('+arg+'.cursor(), ')
s=s.replace('    dfa: &Table<GENERAL>,','    first: Cursor<\'_, GENERAL>,').replace('    debug_assert!(!GENERAL);\n    let (stride, width)', '    debug_assert!(!GENERAL);\n    let dfa = first.table;\n    let (stride, width)')
s=s.replace('    let mut cursors = [dfa.cursor(); N];','    let mut cursors = [dfa.cursor(); N];\n    cursors[0] = first;')
a,b=s.split('    // Deliver the first lane')
b=b.replace('        &self,','        self,').replace('        let bytes = &bytes[start..];','        let dfa = self.table;\n        let bytes = &bytes[start..];').replace('self.max_pattern_len()', 'dfa.max_pattern_len()').replace('self.cursor(), bytes', 'self, bytes').replace('self.is_match(', 'dfa.is_match(').replace('Replay(usize),','Replay(usize, State),').replace('Stop::Replay(step + 1)', 'Stop::Replay(step + 1, states[0])').replace('Stop::Replay(done)', 'Stop::Replay(done, mut state)').replace('''                // Restore the live prefix, then visit each remaining end once.
                let mut cursor = self.cursor();
                for &b in &bytes[done.saturating_sub(overlap)..done] {
                    cursor.advance(b);
                }
                for (i, &b) in bytes[done..].iter().enumerate() {
                    let state = cursor.advance(b);''','''                // Keep its live prefix and visit each remaining end once.
                for (i, &b) in bytes[done..].iter().enumerate() {
                    state = dfa.next_state(state, b);''')
s=a+'''}

impl<const GENERAL: bool> Cursor<'_, GENERAL> {
    // Deliver the first lane'''+b
p.write_text(s)
p=Path('matcher_rs/src/search/batch.rs')
p.write_text(p.read_text().replace('dfa.ordered(text, start,', 'dfa.cursor().ordered(text, start,'))
