from pathlib import Path
import shutil
root=Path(__file__).resolve().parent
src=root.parent/'scale-inspect/matcher_rs/src'
def add(file,text):
 p=src/file
 with p.open('a') as f:f.write('\n'+text+'\n')
def ins(file,anchor,tick,replace=False):
 p=src/file
 text=p.read_text()
 assert text.count(anchor)==1,(file,anchor,text.count(anchor))
 if isinstance(tick,int):tick=f'\n#[cfg(test)] crate::compiler::scale_audit::event({tick},1);\n'
 p.write_text(text.replace(anchor,(anchor if not replace else '')+tick))
shutil.copy(root/'inspect.rs',src/'compiler/scale_audit.rs')
add('compiler/mod.rs','#[cfg(test)] pub(crate) mod scale_audit;')
ins('compiler/input.rs','if let [raw, normalized] = groups','\n            && !super::scale_audit::SEPARATE.load(std::sync::atomic::Ordering::Relaxed)')
add('search/dense.rs','#[cfg(test)] impl<const G:bool> Table<G> { pub(super) fn audit_bytes(&self)->usize {self.rows.len()*4 + self.blocks.len()*32} }')
add('search/mod.rs','''#[cfg(test)] impl Index {
pub(crate) fn audit_scale(&self)->String{
 match self{
 Self::Automaton{index,start,..}=>{
 let (k,f,b)=match index { Backend::Dfa(d)=>("dfa",d.filtered(),d.audit_bytes()),Backend::General(d)=>("general",d.filtered(),d.audit_bytes())};
 let s=match start{Start::NonAscii=>"nonascii",Start::Shared(_)=>"shared",Start::Any=>"any"};
 format!("{k}\\t{s}\\t{}\\t{b}",f as u8)
 },
 _=>format!("{}\\t-\\t0\\t0",match self{Self::Literal{..}=>"lit",Self::Prefix(_)=>"prefix",Self::Charwise(_)=>"char",Self::Bytewise(_)=>"byte",_=>unreachable!()})
 }
}
}''')
m='compiler/masked.rs'
ins(m,'let mut masks = self.initial;',0)
ins(m,'let early = self.no_veto != 0 && (witness || self.no_veto == !masks[3]);','\ncrate::compiler::scale_audit::event(1,early as usize);')
ins(m,'let hit = self.patterns[term];',2)
ins(m,'if masks[3] == u64::MAX {',3)
ins(m,'if proved != 0 && (witness || proved == self.no_veto) {',4)
l='search/lanes.rs'
ins(l,'return blocks.visit_ids(delivery == IdScan::Progressive, hit);','crate::compiler::scale_audit::event(5,1);return blocks.visit_ids(delivery == IdScan::Progressive, hit);',True)
ins(l,'if dfa.can_split(bytes.len()) {\n                let overlap = dfa.max_pattern_len() - 1;',6)
ins(l,'return dfa.occurrences(bytes, 0, |_| true, |id, _| hit(id));','crate::compiler::scale_audit::event(7,1);return dfa.occurrences(bytes, 0, |_| true, |id, _| hit(id));',True)
ins(l,'if !early && let Some(blocks) = self.blocks(text, true) {',8)
ins(l,'self.occurrences(text, hit)\n    }\n\n    pub(crate) fn plain_blocks','crate::compiler::scale_audit::event(9,1);self.occurrences(text, hit)\n    }\n\n    pub(crate) fn plain_blocks',True)
ins('compiler/dispatch.rs','if let Some(plan) = self.independent_starts(text) {',10)
q='query/position.rs'
ins(q,'if let Some(group) = self.joint_fold().or_else(|| self.combined_index()) {',11)
ins(q,'return self.uncounted_folded(group, text, scratch, goal);','crate::compiler::scale_audit::event(12,1);return self.uncounted_folded(group, text, scratch, goal);',True)
ins(q,'let Some(cut) = self.scan_normalized(index, group, text, scratch, goal)? else {',13)
ins(q,'let record = |pattern: usize, span: Range<usize>| {',14)
ins(q,'complete &= target.threshold == 1;',15)
ins(q,'if changed {\n                            complete = false;',16)
ins(q,'let changed = if REMAPPED && let Some(raw) = &group.raw_words[pattern] {','crate::compiler::scale_audit::event(20,1);let changed = if REMAPPED && let Some(raw) = &group.raw_words[pattern] {',True)
ins(q,'let identity = view.has_identity_offsets();','\ncrate::compiler::scale_audit::event(21, usize::from(matches!(view.text,Cow::Owned(_))));')
ins(q,'if !group.raw_words.is_empty() {',22)
s='query/scratch.rs'
ins(s,'let facts = &compiled.facts;\n        if !self.proved.mark_growing(fact) {','crate::compiler::scale_audit::event(17,1);let facts = &compiled.facts;\n        if !self.proved.mark_growing(fact) {',True)
ins(s,'let slot = fact % self.waiting.len();',18)
ins(s,'self.nominations.push(fact);',19)
