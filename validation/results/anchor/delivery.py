from pathlib import Path
p=Path('matcher_rs/src/compiler/anchors.rs')
s=p.read_text().replace('use crate::syntax::UNCONDITIONAL;', 'use crate::{search::IdScan, syntax::UNCONDITIONAL};').replace('pub(crate) early_witness: bool,','pub(crate) witness: IdScan,').replace('        for segments in segments.chunk_by','        let mut witness=IdScan::Buffered;\n        for segments in segments.chunk_by').replace('            // The first positive','''            if positive == segments.len() {
                witness=IdScan::Progressive;
            }
            // The first positive''').replace('        let mut early_witness = false;\n','').replace('early_witness = true;','witness=IdScan::Immediate;').replace('            early_witness,','            witness,')
p.write_text(s)
p=Path('matcher_rs/src/query/anchors.rs')
s=p.read_text().replace('    views::Projected,','    search::IdScan, views::Projected,').replace('let witness = output.is_none();','let delivery = if output.is_none() { plan.witness } else { IdScan::Buffered };',1).replace('if witness {','if delivery != IdScan::Buffered {',1).replace('.group_ids(view, witness && plan.early_witness, scan);','.scan_ids(view, delivery,scan);')
p.write_text(s)
p=Path('matcher_rs/src/search/mod.rs')
p.write_text(p.read_text().replace('use lanes::{MAX_OVERLAP_PATTERN','use lanes::{IdScan,MAX_OVERLAP_PATTERN'))
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('// Defer output-chain','''// Choose how soon to deliver evidence, without changing which ends are owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdScan {
    // A single term may suffice.
    Immediate,
    // A conjunction may settle after the first small block.
    Progressive,
    // No early proof is possible.
    Buffered,
}

// Defer output-chain''').replace('''        if let Some(blocks) = self.blocks(text, true) {
            return blocks.visit_ids(early,hit);
        }''','''        let delivery = if early { IdScan::Immediate } else { IdScan::Buffered };
        self.scan_ids(text,delivery,hit)
    }
    pub(crate) fn scan_ids<B>(&self,text:&str,delivery:IdScan,mut hit:impl FnMut(usize)->ControlFlow<B>)->ControlFlow<B>{
        if delivery != IdScan::Immediate && let Some(blocks) = self.blocks(text, true) {
            return blocks.visit_ids(delivery == IdScan::Progressive, hit);
        }''')
s=s.replace('''        mut hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let delivery''','''        hit: impl FnMut(usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let delivery''')
s=s.replace('''        let mut begin:usize=0;
        while begin < self.bytes.len() {
            let block=if early && begin==0 && self.bytes.len()>=2*MIN_EVIDENCE_BYTES { MIN_EVIDENCE_BYTES } else {BLOCK};
            let end=begin.saturating_add(block).min(self.bytes.len());''','''        // Flush a small prefix once for possible conjunctions. After a miss
        // amortize overlap across full blocks, just as for exhaustive queries.
        let mut block=if early && self.bytes.len()>=2*MIN_EVIDENCE_BYTES { MIN_EVIDENCE_BYTES } else {BLOCK};
        let mut begin:usize=0;
        while begin < self.bytes.len() {
            let end=begin.saturating_add(block).min(self.bytes.len());''').replace('            begin=end;','            begin=end;\n            block=BLOCK;')
p.write_text(s)
