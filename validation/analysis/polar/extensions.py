"""Variant using a pointer-sized cursor to encourage sign extension at load."""
from pathlib import Path
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text().replace('    state: State,\n}', '    state: isize,\n}',1)
s=s.replace('''        let state = self.state as usize;
        self.state = if !GENERAL || table.blocks.is_empty() {
            debug_assert!(table.contains_row(self.state));
            let offset = if GENERAL {
                state as isize
            } else {
                self.state as i32 as isize
            };''','''        let next = if !GENERAL || table.blocks.is_empty() {
            debug_assert!(table.contains_row(self.state as State));''')
s=s.replace('''            unsafe { *column.offset(offset) }
        } else {
            let edge = table.rows[state + class / BLOCK];''','''            unsafe { *column.offset(self.state) }
        } else {
            let edge = table.rows[self.state as usize + class / BLOCK];''')
s=s.replace('''        self.state
    }
}

// Rows''','''        self.state = Self::offset(next);
        next
    }

    #[inline]
    fn offset(state: State) -> isize {
        if GENERAL { state as isize } else { state as i32 as isize }
    }
}

// Rows''')
s=s.replace('Cursor { table: self, state }.advance(b)', 'Cursor { table: self, state: Cursor::<GENERAL>::offset(state) }.advance(b)')
p.write_text(s)
