from pathlib import Path
import sys
def change(p,a,b):
 p=Path('matcher_rs/src/'+p+'.rs');s=p.read_text()
 assert s.count(a)==1
 p.write_text(s.replace(a,b))
if sys.argv[1]=='all':
 change('compiler/plan','JointFold(Transform),','JointFold { pipeline: Transform, early: bool },')
 change('compiler/plan','EvaluationPlan::JointFold(pipeline)','EvaluationPlan::JointFold { pipeline, early: rules.iter().any(|r| !r.has_negative) }')
 change('compiler/plan','EvaluationPlan::JointFold(_)', 'EvaluationPlan::JointFold { .. }')
 change('compiler/mod','EvaluationPlan::JointFold(pipeline)','EvaluationPlan::JointFold { pipeline, .. }')
 change('compiler/group','EvaluationPlan::JointFold(_)','EvaluationPlan::JointFold { .. }')
 change('compiler/plan','    pub(crate) fn deferred_veto','''    pub(crate) fn joint_early(&self) -> bool {
        matches!(self.evaluation_plan, EvaluationPlan::JointFold { early: true, .. })
    }

    #[inline]
    pub(crate) fn deferred_veto''')
 change('query/position','let witness = matches!(goal, Goal::Witness);','''// If every rule has a veto, a prefix cannot settle a witness.
        let witness = matches!(goal, Goal::Witness) && self.joint_early();''')
if sys.argv[1] in ('strip','mask'):
 p=Path('matcher_rs/src/search/lanes.rs');s=p.read_text()
 # keep the existing maximum activation width, but always bound the output of a block
 s=s.replace('const BLOCK: usize = 8192;', 'const BLOCK: usize = 3584;')
 k=s.index('const CAPACITY:')
 s=s[:k]+'''const CAPACITY: usize = BLOCK.div_ceil(LANES) + MAX_OVERLAP_PATTERN + LANES;
'''+s[s.index('const MIN_LANE_BYTES:',k):]
 k=s.index('// Defer output-chain')
 s=s[:k]+s[s.index('pub(crate) struct PlainBlocks',k):]
 k=s.index('        let mut hits = LaneHits')
 e=s.index('        // Flush a small',k)
 s=s[:k]+'''        let mut tape = [[MaybeUninit::<State>::uninit(); CAPACITY]; LANES];
'''+s[e:]
 k=s.index('            if self.scan_block(')
 e=s.index('            begin = end;',k)
 s=s[:k]+'''            let from = begin.saturating_sub(self.overlap);
            let bytes = &self.bytes[from..end];
            let (stride, width) = layout::<LANES>(bytes.len(), self.overlap);
            self.dfa.fill_tape(bytes, stride, width, &mut tape);
            let mut previous=0;
            for (lane, states) in tape.iter().enumerate(){
                let skip=if lane==0 { begin-from } else { width-stride };
                let base=self.offset+from+lane*stride+skip;
                // SAFETY: fill_tape wrote every slot up to width.
                let states=unsafe { states[skip..width].assume_init_ref() };
                let mut emit=|state, i|{
                    if LITERALS && previous==state {return ControlFlow::Continue(());}
                    previous=state;
                    for id in self.dfa.outputs(state) {
                        if !fresh(id) { break; }
                        on_hit(id,base+i+1)?;
                    }
                    ControlFlow::Continue(())
                };
                let (blocks,tail)=states.as_chunks::<8>();
                for (i,row) in blocks.iter().enumerate(){
                    let mut mask=0u32;
                    for (j,&state) in row.iter().enumerate(){
                        mask |= u32::from(self.dfa.is_match(state))<<j;
                    }
                    while mask!=0 {
                        let j=mask.trailing_zeros() as usize;
                        mask &= mask-1;
                        emit(row[j],i*8+j)?;
                    }
                }
                for (j,&state) in tail.iter().enumerate(){
                    if self.dfa.is_match(state){emit(state,blocks.len()*8+j)?;}
                }
            }
'''+s[e:]
 k=s.index('    // A full lane signals')
 e=s.index('    fn race<const',k)
 s=s[:k]+'''}

impl Dfa {
    #[inline(never)]
    fn fill_tape(&self, bytes:&[u8],stride:usize,width:usize,tape:&mut [[MaybeUninit<State>;CAPACITY];LANES]) {
        let lanes: [&[u8]; LANES] = std::array::from_fn(|i| &bytes[i*stride..][..width]);
        let mut cursors=[self.cursor();LANES];
        assert!(width<=CAPACITY);
        for step in 0..width{
            for i in 0..LANES {
                tape[i][step].write(cursors[i].advance(lanes[i][step]));
            }
        }
    }

'''+s[e:]
 p.write_text(s)
if sys.argv[1]=='lane-mask':
 p=Path('matcher_rs/src/search/lanes.rs');s=p.read_text()
 k=s.index('            for (lane, state) in states.iter().copied().enumerate() {',s.index('    fn scan_block('))
 e=s.index('                let pos = start + lane',k)
 s=s[:k]+'''            let mut mask=0u32;
            for (lane,&state) in states.iter().enumerate(){
                mask |= u32::from(self.dfa.is_match(state))<<lane;
            }
            if step < width-stride {mask &= 1;}
            while mask != 0 {
                let lane=mask.trailing_zeros() as usize;
                mask &= mask-1;
                let state=states[lane];
'''+s[e:];p.write_text(s)
