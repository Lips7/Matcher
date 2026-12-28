from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            return blocks.visit_ends''','''        if text.len() >= 128
            && let Some(blocks) = self.blocks(text, false)
        {
            return blocks.visit_ends''')
s=s.replace('''        self.blocks(text, false)
    }

    fn blocks''','''        if text.len() < MIN_BLOCK_BYTES {
            return None;
        }
        self.blocks(text, false)
    }

    fn blocks''')
s=s.replace('''        let minimum = if group {
            MIN_EVIDENCE_BYTES
        } else {
            MIN_BLOCK_BYTES
        };''','''        // Exhaustive literals can fill the small ordered buffer after
        // eight accepting columns. Avoid replay when a block gives each
        // lane two pattern widths and the overlap remains bounded.
        let minimum = if group {
            MIN_EVIDENCE_BYTES
        } else {
            (2 * LANES).saturating_mul(*max_len)
        };''')
p.write_text(s)
