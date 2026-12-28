from pathlib import Path
p=Path('matcher_rs/src/compiler/anchors.rs')
s=p.read_text().replace('    pub(crate) early_witness: bool,','    pub(crate) early_witness: bool,\n    pub(crate) has_positive: bool,').replace('        for segments in segments.chunk_by','        let mut has_positive=false;\n        for segments in segments.chunk_by').replace('            // The first positive','            has_positive |= positive == segments.len();\n            // The first positive').replace('            early_witness,','            early_witness,\n            has_positive,')
p.write_text(s)
p=Path('matcher_rs/src/query/anchors.rs')
s=p.read_text().replace('let witness = output.is_none();','let witness = output.is_none() && plan.has_positive;',1).replace('.group_ids(view, witness && plan.early_witness, scan);','.anchor_ids(view, witness,plan.early_witness,scan);')
p.write_text(s)
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        if let Some(blocks) = self.blocks(text, true) {
            return blocks.visit_ids(early,hit);
        }''','''        self.anchor_ids(text,early,true,hit)
    }
    pub(crate) fn anchor_ids<B>(&self,text:&str,early:bool,instant:bool,mut hit:impl FnMut(usize)->ControlFlow<B>)->ControlFlow<B>{
        if !(early && instant) && let Some(blocks) = self.blocks(text, true) {
            return blocks.visit_ids(early,hit);
        }''')
s=s.replace('''        mut hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.anchor_ids''','''        hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.anchor_ids''')
p.write_text(s)
