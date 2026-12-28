from pathlib import Path
import os
L=Path(os.environ["L"])
p=Path("matcher_rs/src/search/batch.rs")
src=(L/"batch.orig").read_text()
src=src.replace("            let mut pos = 0;", """            const PREFIX: usize = 128;
            let limit = if ORDERED {len} else {len.min(PREFIX)};
            let mut pos = 0;""").replace("while pos < len {","while pos < limit {")
src=src.replace("            for bytes in &mut bytes {", """            if !ORDERED && pos == PREFIX && len >= MIN_BLOCK_BYTES && dfa.max_pattern_len() <= super::MAX_OVERLAP_PATTERN {
                for lane in 0..4 {
                    let row = ids[lane];
                    if !bytes[lane].is_empty() && let Some((state, end)) = dfa.witness_blocks(bytes[lane], pos) {
                        hit(lane, row, dfa, state, texts[row].len() - bytes[lane].len() + end);
                    }
                }
                bytes.fill(&[]);
                continue;
            }
            for bytes in &mut bytes {""")
p.write_text(src)
p=Path("matcher_rs/src/search/lanes.rs")
src=(L/"lanes.orig").read_text()
src=src.replace('''    // Select a suffix containing''','''    #[inline(never)]
    pub(super) fn witness_blocks(&self, bytes: &[u8], checked: usize) -> Option<(State,usize)> {
        let overlap = self.max_pattern_len() - 1;
        for pos in (checked..bytes.len()).step_by(LANES * 256) {
            let offset = pos.saturating_sub(overlap);
            let rest = &bytes[offset..bytes.len().min(pos.saturating_add(LANES * 256))];
            let (stride, _) = layout::<LANES>(rest.len(), overlap);
            if let ControlFlow::Break(hit) = scan_lanes::<LANES, _, _>(self, rest, overlap, |states, step| {
                let lane = states.iter().position(|&s| self.is_match(s)).unwrap();
                ControlFlow::Break((states[lane], offset + lane * stride + step + 1))
            }) {
                return Some(hit)
            }
        }
        None
    }

    // Select a suffix containing''')
p.write_text(src)
