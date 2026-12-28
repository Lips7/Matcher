from pathlib import Path
import os
L=Path(os.environ["L"])
exec((L/'v4.py').read_text())
p=Path("matcher_rs/src/search/batch.rs")
src=p.read_text().replace('                    if bytes[lane].len() >= MIN_BLOCK_BYTES {','                    if bytes[lane].len() >= 2 * PROBE {')
src=src.replace('''            // Keep early witnesses in the interleaved loop.
            const PROBE: usize = 4 * super::MAX_OVERLAP_PATTERN;''','''            // Give each lane four pattern widths to finish early.
            const PROBE: usize = 4 * super::MAX_OVERLAP_PATTERN;''').replace('''            // With four lanes still live after a full prefix, search the
            // ends of long rows before racing windows over their middles.''','''            // If a full probe ran between refills, finish longer rows
            // independently. The overlap for any live prefix lies within
            // this probe. Smaller rows retain their current cursor.''')
p.write_text(src)
p=Path("matcher_rs/src/search/lanes.rs")
src=p.read_text().replace('''        let end = bytes.len() - MAX_OVERLAP_PATTERN;
        let left = end + self.max_pattern_len() - 1;
        self.race::<SHORT_LANES>(bytes, left)
            .or_else(|| self.race::<SHORT_LANES>(&bytes[..left], checked))''','''        let tail = bytes.len() - MAX_OVERLAP_PATTERN;
        let end = tail + (self.max_pattern_len() - 1);
        self.race::<SHORT_LANES>(bytes, end)
            .or_else(|| self.race::<SHORT_LANES>(&bytes[..end], checked))''')
p.write_text(src)
p=Path('matcher_rs/src/search/batch.rs')
src=p.read_text().replace('''                for lane in 0..4 {
                    if bytes[lane].len() >= 2 * PROBE {''','''                // Two groups of four windows add at most eight pattern
                // widths of warm-up. Keep that below one eighth of a row.
                let minimum = (2 * PROBE).max(64 * dfa.max_pattern_len());
                for lane in 0..4 {
                    if bytes[lane].len() >= minimum {''')
p.write_text(src)
