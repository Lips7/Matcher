from pathlib import Path
import os
L=Path(os.environ["L"])
exec((L/'v4.py').read_text())
p=Path("matcher_rs/src/search/batch.rs")
src=p.read_text().replace('                    if bytes[lane].len() >= MIN_BLOCK_BYTES {','                    if bytes[lane].len() >= 2 * PROBE {')
p.write_text(src)
p=Path("matcher_rs/src/search/lanes.rs")
src=p.read_text()
src=src.replace('''        let end = bytes.len() - MAX_OVERLAP_PATTERN;
        let left = end + self.max_pattern_len() - 1;
        self.race::<SHORT_LANES>(bytes, left)
            .or_else(|| self.race::<SHORT_LANES>(&bytes[..left], checked))''','''        let end = bytes.len() - (MAX_OVERLAP_PATTERN - (self.max_pattern_len() - 1));
        self.race::<SHORT_LANES>(bytes, end)
            .or_else(|| self.race::<SHORT_LANES>(&bytes[..end], checked))''')
src=src.replace('''        self.race::<LANES>(bytes, checked)
            .map_or''','''        if self.max_pattern_len() <= MAX_OVERLAP_PATTERN && bytes.len() >= 8 * MAX_OVERLAP_PATTERN {
            self.witness_middle(bytes, checked)
        } else {
            self.race::<LANES>(bytes, checked)
        }
            .map_or''')
p.write_text(src)
