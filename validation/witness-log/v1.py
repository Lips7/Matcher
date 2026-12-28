from pathlib import Path
import os
L=Path(os.environ["L"])
p=Path("matcher_rs/src/search/batch.rs")
src=(L/"batch.orig").read_text()
src=src.replace("            let mut pos = 0;", """
            let probe = dfa.max_pattern_len().max(super::MAX_OVERLAP_PATTERN);
            let split = !ORDERED && len >= MIN_BLOCK_BYTES && dfa.can_split(len.saturating_sub(probe));
            let len = if split {probe} else {len};
            let mut pos = 0;""")
src=src.replace("            for bytes in &mut bytes {", """            if split && pos == len {
                for lane in 0..4 {
                    if !bytes[lane].is_empty() {
                        let row = ids[lane];
                        if let Some((state, end)) = dfa.witness_state(bytes[lane], pos) {
                            hit(lane, row, dfa, state, texts[row].len() - bytes[lane].len() + end);
                        }
                        bytes[lane] = &[];
                    }
                }
            }
            for bytes in &mut bytes {""")
p.write_text(src)
p=Path("matcher_rs/src/search/lanes.rs")
src=(L/'lanes.orig').read_text()
src=src.replace('''    // Select a suffix containing''','''    pub(super) fn witness_state(&self, bytes: &[u8], checked: usize) -> Option<(State,usize)> {
        let overlap = self.max_pattern_len() - 1;
        let offset = checked.saturating_sub(overlap);
        let rest = &bytes[offset..];
        let (stride, _) = layout::<LANES>(rest.len(), overlap);
        scan_lanes::<LANES, _, _>(self, rest, overlap, |states, step| {
            let lane = states.iter().position(|&s| self.is_match(s)).unwrap();
            ControlFlow::Break((states[lane], offset + lane * stride + step + 1))
        })
        .break_value()
    }

    // Select a suffix containing''')
p.write_text(src)
