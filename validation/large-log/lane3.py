from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        if text.len() >= 128
            && let Some(blocks) = self.blocks(text, false)''','''        if text.len() >= 2 * MIN_LANE_BYTES
            && let Some(blocks) = self.blocks(text, false)''')
s=s.replace('''        // Exhaustive literals can fill the small ordered buffer after
        // eight accepting columns. Avoid replay when a block gives each
        // lane two pattern widths and the overlap remains bounded.
        let minimum = if group {
            MIN_EVIDENCE_BYTES
        } else {
            (2 * LANES).saturating_mul(*max_len)
        };
        if text.len() < minimum
            || *max_len == 0
            || *max_len > MAX_OVERLAP_PATTERN
            || (!group && dfa.filtered())
        {
            return None;
        }
''','''        if *max_len == 0 || *max_len > MAX_OVERLAP_PATTERN || (!group && dfa.filtered()) {
            return None;
        }
        if group {
            if text.len() < MIN_EVIDENCE_BYTES {
                return None;
            }
        } else if text.len() < MIN_BLOCK_BYTES
            && (*max_len > text.len() / (2 * LANES)
                || dfa.patterns_len() <= text.len() / SHORT_LANES)
        {
            // The ordered scanner can retire in its first lane. Buffer
            // shorter inputs only when the dictionary exceeds that lane's
            // byte count and each block lane has two pattern widths.
            return None;
        }
''')
p.write_text(s)
