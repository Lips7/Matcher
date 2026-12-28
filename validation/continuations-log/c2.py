from pathlib import Path
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text().replace('    pub(super) table:', '    table:').replace("impl<const GENERAL: bool> Cursor<'_, GENERAL> {", """impl<'a, const GENERAL: bool> Cursor<'a, GENERAL> {
    pub(super) fn table(&self) -> &'a Table<GENERAL> {
        self.table
    }
""")
s=s.replace('''        assert!(state <= self.last_row);
        Cursor { table: self, state }.advance(b)''','''        self.cursor_at(state).advance(b)
    }

    #[inline]
    pub(super) fn cursor_at(&self, state: State) -> Cursor<'_, GENERAL> {
        assert!(state <= self.last_row);
        Cursor { table: self, state }''')
p.write_text(s)
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('first.table;', 'first.table();').replace('self.table;', 'self.table();')
s=s.replace('Stop::Replay(done, mut state)', 'Stop::Replay(done, state)').replace('''                for (i, &b) in bytes[done..].iter().enumerate() {
                    state = dfa.next_state(state, b);''','''                let mut cursor = dfa.cursor_at(state);
                for (i, &b) in bytes[done..].iter().enumerate() {
                    let state = cursor.advance(b);''').replace('''    // to serial scanning with bounded replay and no per-query allocation.''','''    // to serial scanning from the first lane's last state.''').replace('Stop::Replay(', 'Stop::Resume(').replace('Replay(usize, State),','Resume(usize, State),')
p.write_text(s)
