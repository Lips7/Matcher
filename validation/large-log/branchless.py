from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            return blocks.visit_ends''','''        if text.len()>=64 && let Some((dfa, super::Start::Any))=self.unfiltered_dfa() &&
            dfa.patterns_len()>100 && dfa.max_pattern_len()<=MAX_OVERLAP_PATTERN && dfa.can_split(text.len()) {
            return dfa.compact(text.as_bytes(), fresh, hit);
        }
        if text.len() >= MIN_BLOCK_BYTES
            && let Some(blocks) = self.plain_blocks(text)
        {
            return blocks.visit_ends''')
s=s.replace('''impl Dfa {
    fn race''','''impl Dfa {
    #[inline(never)]
    fn compact<B>(
        &self, bytes: &[u8],
        mut fresh: impl FnMut(usize)->bool,
        mut hit: impl FnMut(usize,Range<usize>)->ControlFlow<B>
    )->ControlFlow<B> {
        const N:usize=4;
        const W:usize=512;
        let mut pairs = [[MaybeUninit::<(State,u32)>::uninit();W];N];
        let overlap=self.max_pattern_len()-1;
        let mut begin=0usize;
        while begin<bytes.len() {
            let start=begin.saturating_sub(overlap);
            let end=bytes.len().min(start.saturating_add(N*W-(N-1)*(overlap+N-1)));
            let block=&bytes[start..end];
            let (stride,width)=layout::<N>(block.len(),overlap);
            let lanes: [&[u8];N]=std::array::from_fn(|i|&block[i*stride..][..width]);
            assert!(width<=W);
            let mut counts=[0usize;N];
            let mut cursors=[self.cursor();N];
            for step in 0..width {
                for lane in 0..N {
                    let state=cursors[lane].advance(lanes[lane][step]);
                    // SAFETY: each count increases at most once per step.
                    unsafe { pairs[lane].get_unchecked_mut(counts[lane]).write((state,step as u32)); }
                    counts[lane]+=usize::from(self.is_match(state));
                }
            }
            for lane in 0..N {
                let base=start+lane*stride;
                let skip=if lane==0 {begin-start} else {width-stride};
                for slot in &pairs[lane][..counts[lane]] {
                    // SAFETY: each slot before count has been written.
                    let (state, step) = unsafe { slot.assume_init() };
                    if (step as usize)<skip {continue;}
                    let end=base+step as usize+1;
                    for id in self.outputs(state) {
                        if !fresh(id) {break;}
                        hit(id,end-self.pattern_len(id)..end)?;
                    }
                }
            }
            begin=end;
        }
        ControlFlow::Continue(())
    }

    fn race''')
p.write_text(s)
