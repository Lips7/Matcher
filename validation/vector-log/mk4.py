exec(open(__file__.replace("mk4","mk3")).read().replace('replace("mk3","mk1")','replace("mk4","mk1")'))
replace("search/batch.rs","""    // The first matching state""","""    #[inline(never)]
    fn skip_group(&self, cursors: &mut [Cursor<'_, false>; 4], bytes: &mut [&[u8]; 4], step: usize) -> usize {
        let Some(filter) = &self.filter else { return usize::MAX; };
        let overlap = self.dfa.max_pattern_len()-1;
        let mut skipped = 0;
        for (cursor, bytes) in cursors.iter_mut().zip(bytes.iter_mut()) {
            if bytes.is_empty() { continue; }
            if bytes.len() >= step + 64 {
                let tail = &bytes[step-overlap..];
                let delta = filter.skip(tail).saturating_sub(overlap);
                if delta > 0 {
                    skipped += delta;
                    cursor.reset();
                    *bytes = &bytes[step + delta..];
                    continue;
                }
            }
            *bytes = &bytes[step..];
        }
        if skipped > 128 { step } else { usize::MAX }
    }

    // The first matching state""")
replace("search/batch.rs","""        let mut bytes: [&[u8]; 4] = [&[]; 4];""","""        let mut bytes: [&[u8]; 4] = [&[]; 4];
        let mut ceiling = if ORDERED || self.filter.is_none() { usize::MAX } else { 64 };""")
replace("search/batch.rs","""            let mut pos = 0;""","""            let len = len.min(ceiling);
            let mut pos = 0;""")
replace("search/batch.rs","""            for bytes in &mut bytes {""","""            if !ORDERED && pos == ceiling {
                ceiling = self.skip_group(&mut cursors, &mut bytes, pos);
                continue;
            }
            for bytes in &mut bytes {""")
