from pathlib import Path
import os
L=Path(os.environ["L"])
p=Path("matcher_rs/src/search/batch.rs")
src=(L/"batch.orig").read_text()
src=src.replace("            let mut pos = 0;", """
            let len = if ORDERED {len} else {len.min(256)};
            let mut pos = 0;""")
src=src.replace("            for bytes in &mut bytes {", """            if !ORDERED && pos == 256 && len == 256 && dfa.max_pattern_len() <= pos {
                for lane in 0..4 {
                    if bytes[lane].len() >= MIN_BLOCK_BYTES {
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
src=p.read_text()
src=src.replace('''        let (stride, _) = layout::<LANES>(rest.len(), overlap);
        scan_lanes::<LANES, _, _>(self, rest, overlap, |states, step| {''','''        let (stride, _) = layout::<SHORT_LANES>(rest.len(), overlap);
        scan_lanes::<SHORT_LANES, _, _>(self, rest, overlap, |states, step| {''',1)
p.write_text(src)
