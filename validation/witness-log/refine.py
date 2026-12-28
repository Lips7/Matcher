from pathlib import Path
p=Path('matcher_rs/src/query/literals/plain.rs')
s=p.read_text()
s=s[:s.index('        let text = match self.windows(text,WindowGoal::Any)')] + '''
        let text = if let Some(w) = self.windows(text, WindowGoal::Any) {
            if !PROBED
                && text.len() >= crate::search::MIN_BLOCK_BYTES
                && let PlainIndex::Search { index, .. } = &self.scan
                && w.initial_candidate(text)
                && let Some(id) = index.probe_any(text)
            {
                return Some(id);
            }
            match w.any(self.patterns(), text){
                Ok(hit) => return hit,
                Err(base) => &text[base..],
            }
        } else {
            text
        };
''' +s[s.index('        match &self.scan {\n            PlainIndex::Split(s) => s.any'):]
p.write_text(s)
p=Path('matcher_rs/src/search/window.rs')
s=p.read_text()
s=s.replace('''                let Some(start) = pos.checked_sub(self.offset as usize) else {
                    return None;
                };''','''                let start = pos.checked_sub(self.offset as usize)?;''')
s=s[:s.index('    #[inline(never)]\n    pub(crate) fn any')] + '''
    // On a long document settle a likely immediate witness before starting
    // the vector loop. All other positions still reach the full search.
    #[inline]
    pub(crate) fn initial_candidate(&self, text: &str) -> bool {
        self.candidate(load(text.as_bytes()))
    }

    // A witness may be returned as soon as its anchor is verified.
    // Charge each candidate at least one check and each bucket entry
    // one more if needed. On a burst, leave the unverified anchor and
    // all possible starts that contain it for the fallback scanner.
    #[inline(never)]
    pub(crate) fn any(&self, patterns: Patterns<'_>, text: &str) -> Result<Option<usize>, usize> {
        use std::ops::ControlFlow;
        const STEP: usize = 12;
        let bytes = text.as_bytes();
        if let Some(pairs) = &self.pairs && bytes.len() >= 64 + 3 {
            let mut until = 0;
            let scan = pairs.backend.scan(&pairs.tables,bytes, |pos, _| {
                let x = load(&bytes[pos..]);
                let bucket = self.bucket(x);
                until = until.max(pos) + STEP * bucket.len().max(1);
                if until > pos + 2 * STEP {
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
                    // Full vectors cover every four-byte anchor, including
                    // the last one. Only the final triple is outstanding.
                    debug_assert_eq!(pos + 3, bytes.len());
                    let x = load_three(&bytes[pos..]);
                    return Ok(self.bucket(x).iter().find(|e| e.len == 3 && x == e.bytes).map(|e|e.pattern as usize));
                }
            }
        }
        self.first(patterns, text, true).map(|hit|hit.map(|h|h.pattern))
    }

''' + s[s.index('    // A competing anchor'):]
p.write_text(s)
