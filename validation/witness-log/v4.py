from pathlib import Path
import os
L=Path(os.environ["L"])
p=Path("matcher_rs/src/search/batch.rs")
src=(L/"batch.orig").read_text()
src=src.replace("            let mut pos = 0;", """            // Keep early witnesses in the interleaved loop.
            const PROBE: usize = 4 * super::MAX_OVERLAP_PATTERN;
            let len = if ORDERED { len } else { len.min(PROBE) };
            let mut pos = 0;""")
src=src.replace("            for bytes in &mut bytes {", """            // With four lanes still live after a full prefix, search the
            // ends of long rows before racing windows over their middles.
            if !ORDERED && pos == PROBE && dfa.max_pattern_len() <= super::MAX_OVERLAP_PATTERN {
                for lane in 0..4 {
                    if bytes[lane].len() >= MIN_BLOCK_BYTES {
                        let row = ids[lane];
                        if let Some((state, end)) = dfa.witness_middle(bytes[lane], pos) {
                            hit(lane, row, dfa, state, texts[row].len() - bytes[lane].len() + end);
                        }
                        bytes[lane] = &[];
                    }
                }
            }
            for bytes in &mut bytes {""")
p.write_text(src)
p=Path("matcher_rs/src/search/lanes.rs")
src=(L/"lanes.orig").read_text()
i=src.index('    // Select a suffix containing')
j=src.index('\n}',i)
src=src[:i]+'''    fn race<const N: usize>(&self, bytes: &[u8], checked: usize) -> Option<(State, usize)> {
        let overlap = self.max_pattern_len() - 1;
        let offset = checked.saturating_sub(overlap);
        let rest = &bytes[offset..];
        let (stride, _) = layout::<N>(rest.len(), overlap);
        scan_lanes::<N, _, _>(self, rest, overlap, |states, step| {
            let lane = states.iter().position(|&s| self.is_match(s)).unwrap();
            ControlFlow::Break((states[lane], offset + lane * stride + step + 1))
        })
        .break_value()
    }

    // Search the final cache line first. Keep the overlap on both
    // sides so every crossing literal fits in one of the two scans.
    #[inline(never)]
    pub(super) fn witness_middle(&self, bytes: &[u8], checked: usize) -> Option<(State,usize)> {
        let end = bytes.len() - MAX_OVERLAP_PATTERN;
        let left = end + self.max_pattern_len() - 1;
        self.race::<SHORT_LANES>(bytes, left)
            .or_else(|| self.race::<SHORT_LANES>(&bytes[..left], checked))
    }

    // Select a suffix containing a witness for the batch drain. Replaying
    // at most one pattern width restores both the hit and its row offset.
    pub(super) fn witness_suffix<'a>(&self, bytes: &'a [u8], checked: usize) -> &'a [u8] {
        self.race::<LANES>(bytes, checked)
            .map_or(&[], |(_, end)| &bytes[end.saturating_sub(self.max_pattern_len())..])
    }'''+src[j:]
p.write_text(src)
