from pathlib import Path
here=Path(__file__).resolve().parent
root=Path('matcher_rs/src')
def sub(path,old,new,n=1):
 p=root/path;s=p.read_text();assert s.count(old)==n,(old,s.count(old));p.write_text(s.replace(old,new))
def pre(path,anchor,event):sub(path,anchor,event+anchor)
def post(path,anchor,event):sub(path,anchor,anchor+event)
def append(path,s):
 with (root/path).open('a') as f: f.write('\n'+s+'\n')
(root/'trace.rs').write_bytes((here/'trace.rs').read_bytes())
append('lib.rs','#[allow(missing_docs)] pub mod trace;')
(root.parent/'examples').mkdir(exist_ok=True)
(root.parent/'examples'/'footprint.rs').write_text('fn main(){ matcher_rs::trace::run() }\n')
append('search/dense.rs','impl<const G:bool> Table<G>{pub(super) fn bytes(&self)->usize{self.rows.len()*4+self.blocks.len()*32}}')
append('search/xor.rs','''impl Trie<true>{
 pub(super) fn trace(&self)->(&'static str,usize,usize,usize,usize){
 let stride=self.labels.iter().copied().max().unwrap() as usize+1;
 let rows=self.nodes.iter().filter(|n|n.base!=NONE).count();
 let Some(d)=&self.dense else{return ("sparse",stride,rows,self.nodes.len()*16,0)};
 let kind=if d.pitch!=0 {"stripe"}else if !d.compact.is_empty() {"short"}else{"dense"};
 (kind,stride,rows,d.cells.len()*4+d.compact.len()*2,d.reports.len())
 }
}''')
append('search/mod.rs','''impl Index{
 pub(crate) fn trace(&self)->(String,usize,usize,usize,usize){
 match self{
 Self::Charwise(c)=>{
 let (kind,stride,rows,bytes,reports)=c.index.trace();use double_array::CharStart;
 let start=match &c.start{CharStart::Any=>"any",CharStart::NonAscii=>"nonascii",CharStart::Leads(_)=>"leads",CharStart::Pair(_)=>"pair",CharStart::Suffix(_)=>"suffix"};
 (format!("{kind}.{start}"),stride,rows,bytes,reports)
 }
 Self::Automaton{index,..}=>match index{Backend::Dfa(d)=>("dfa".into(),0,0,d.bytes(),0),Backend::General(d)=>("general".into(),0,0,d.bytes(),0)},
 _=>("other".into(),0,0,0,0),
 }
 }
}''')
p='search/xor.rs'
post(p,'        if SCALAR && let Some(rows) = &self.dense {','crate::trace::event("walk");')
pre(p,'        let mut node = self.nodes[0];','crate::trace::event("walk");let mut prev_end=0;')
post(p,'        let mut advance = |label: u32, end| {','crate::trace::step(state,label,end-prev_end);prev_end=end;')
pre(p,'                    let next = self.nodes[child as usize];','crate::trace::fetch(&self.nodes,child as usize);')
sub(p,'    node = self.nodes[state as usize];','    crate::trace::fetch(&self.nodes,state as usize); node = self.nodes[state as usize];',2)
pre(p,'                state = node.fail;\n                if state == 0 {','crate::trace::event("fail");')
sub(p,'visit(state, node.output, end)','{if node.output!=NONE {crate::trace::event("accept");} visit(state, node.output, end)}',2)
pre(p,'            state = self.cells[(state + label as u32) as usize];','crate::trace::step(state,label as u32,ch.len_utf8());crate::trace::fetch(&self.cells,(state + label as u32) as usize);')
pre(p,'            state = self.compact[idx as usize] as u32;','crate::trace::step(state,label,ch.len_utf8());crate::trace::fetch(&self.compact,idx as usize);')
pre(p,'                let report = &self.reports[!state as usize];','crate::trace::report(!state as usize);')
pre(p,'                let report = &self.reports[(!state as u16) as usize];','crate::trace::report((!state as u16)as usize);')
pre(p,'                hit(out as usize, end - p.len as usize..end)?;','crate::trace::event("hit");')
pre('query/literals/plain.rs','            (full, base)','crate::trace::event("full");')
post('search/dense.rs','pub(super) fn advance(&mut self, b: u8) -> State {','crate::trace::event("byte");')
pre('search/lanes.rs','    let mut cursors = [dfa.cursor(); N];','crate::trace::event("lanes");')
