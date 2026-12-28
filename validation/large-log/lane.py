from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            return blocks.visit_ends''','''        if text.len() >= 128
            && let Some(blocks) = self.literal_blocks(text)
        {
            return blocks.visit_ends''')
s=s.replace('''    pub(crate) fn plain_blocks<'a>''','''    #[inline]
    fn literal_blocks<'a>(&'a self,text:&'a str)->Option<PlainBlocks<'a>> {
        if text.len()>=MIN_BLOCK_BYTES {
            return self.plain_blocks(text);
        }
        let (dfa, super::Start::Any) = self.unfiltered_dfa()? else {return None;};
        let len=dfa.max_pattern_len();
        if len>MAX_OVERLAP_PATTERN || len>text.len() / (2*LANES) {return None;}
        Some(PlainBlocks {dfa,bytes:text.as_bytes(),overlap:len-1,offset:0})
    }

    pub(crate) fn plain_blocks<'a>''')
p.write_text(s)
