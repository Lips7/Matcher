from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('blocks.visit_ends::<true, B>(fresh,','blocks.visit_ends::<true, B>(false,fresh,')
s=s.replace('if !early && let Some(blocks) = self.blocks(text, true) {','if let Some(blocks) = self.blocks(text, true) {',1).replace('return blocks.visit_ids(hit);','return blocks.visit_ids(early,hit);')
s=s.replace('self.visit_ends::<false, B>(\n            |_| true,','self.visit_ends::<false, B>(\n            false, |_| true,')
s=s.replace('''    pub(crate) fn visit_ids<B>(
        &self,''','''    pub(crate) fn visit_ids<B>(
        &self,early:bool,''').replace('self.visit_ends::<false, B>(|_| true,','self.visit_ends::<false, B>(early,|_| true,')
s=s.replace('''    fn visit_ends<const LITERALS: bool, B>(
        &self,''','''    fn visit_ends<const LITERALS: bool, B>(
        &self, early:bool,''')
s=s.replace('''        for begin in (0..self.bytes.len()).step_by(BLOCK) {
            let end = begin.saturating_add(BLOCK).min(self.bytes.len());''','''        let mut begin:usize=0;
        while begin < self.bytes.len() {
            let block=if early && begin==0 && self.bytes.len()>=2*MIN_EVIDENCE_BYTES { MIN_EVIDENCE_BYTES } else {BLOCK};
            let end=begin.saturating_add(block).min(self.bytes.len());''')
s=s.replace('''                break;
            }
        }
        ControlFlow::Continue(())
    }

    // A full lane signals''','''                break;
            }
            begin=end;
        }
        ControlFlow::Continue(())
    }

    // A full lane signals''')
assert s.count('begin=end;')==1
p.write_text(s)
