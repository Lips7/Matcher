from pathlib import Path
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text()
s=s.replace('pub(super) first_match: u32,','''// The split in construction order. A flat DFA rotates its accepting
    // rows before the root. General tables keep construction order.
    split: State,''')
s=s.replace('''            debug_assert!(self.state <= table.last_row);
            let column = table.rows.as_ptr().wrapping_byte_add(class);
            // SAFETY: Each byte offset selects a u32 in the first row.
            // A cursor starts at zero or a checked offset. The builder
            // stores only row starts, so every subsequent state leaves
            // room for a complete row in this same immutable allocation.
            unsafe { *column.add(state) }''','''            debug_assert!(table.contains_row(self.state));
            let offset = if GENERAL { state as isize } else { self.state as i32 as isize };
            let column = table.rows.as_ptr().wrapping_add(table.root()).wrapping_byte_add(class);
            // SAFETY: class selects a column in the root row. A cursor
            // starts there or at a checked offset. The builder converts
            // destinations to whole row offsets from that same root.
            // Both the root and destination are in the same allocation.
            unsafe { *column.offset(offset) }''')
s=s.replace('''        u32::try_from(size).ok()?;''','''        u32::try_from(size).ok()?;
        if !GENERAL {
            i32::try_from(size).ok()?;
        }''')
s=s.replace('''        unsafe { storage.set_len(size) };
        let classes''','''        unsafe { storage.set_len(size) };
        if !GENERAL {
            // Nonmatching offsets start at zero. Give accepting rows
            // negative offsets from the same root, without padding.
            // The sign of any state OR now tells whether any lane hit.
            let relative = |row: State| row.wrapping_sub(size as State);
            for dest in &mut storage {
                if *dest >= hi as State {
                    *dest = relative(*dest);
                }
            }
            storage.rotate_left(hi);
            for range in &mut deeper {
                // These ranges start at the shortest terminal depth, so
                // their upper bound already lies in the accepting half.
                // Unsigned order is retained across the unused middle.
                debug_assert!(range.end < size as State);
                range.end = relative(range.end);
            }
        }
        let classes''').replace('first_match: hi as u32,','split: hi as u32,')
s=s.replace('''    #[inline]
    pub(crate) fn next_state''','''    #[inline]
    fn root(&self) -> usize {
        if GENERAL { 0 } else { self.rows.len() - self.split as usize }
    }

    // Flat storage fits in i32. An offset below -root maps above
    // i32::MAX and cannot pass this whole-row check.
    #[inline]
    fn contains_row(&self, state: State) -> bool {
        state.wrapping_add(self.root() as State) <= self.last_row
    }

    #[inline]
    pub(crate) fn next_state''')
s=s.replace('assert!(state <= self.last_row);','assert!(self.contains_row(state));')
s=s.replace('state >= self.first_match','if GENERAL { state >= self.split } else { (state as i32) < 0 }')
s=s.replace('''        head_index(self.rows.len(), state as usize, self.head_scale)''','''        debug_assert!(self.is_match(state));
        if GENERAL {
            head_index(self.rows.len(), state as usize, self.head_scale)
        } else {
            head_index(state.wrapping_neg() as usize, 0, self.head_scale)
        }''')
p.write_text(s)
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        let mut matched = false;
        for i in 0..N {
            states[i] = cursors[i].advance(lanes[i][step]);
            matched |= dfa.is_match(states[i]);
        }
        if matched {''','''        let mut aggregate = 0;
        for i in 0..N {
            states[i] = cursors[i].advance(lanes[i][step]);
            aggregate |= states[i];
        }
        let matched = if GENERAL {
            states.iter().any(|&s| dfa.is_match(s))
        } else {
            dfa.is_match(aggregate)
        };
        if matched {''')
p.write_text(s)
