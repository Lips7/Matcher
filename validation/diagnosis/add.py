from pathlib import Path
import sys
here=Path(__file__).resolve().parent
version=sys.argv[1]
root=here/'src'/version/'matcher_rs'
src=root/'src'
legacy=version=='old'
def replace(path,old,new,n=1):
    p=src/path
    s=p.read_text()
    if n>=0 and s.count(old)!=n:raise RuntimeError(path,s.count(old),old)
    if not s.count(old):raise RuntimeError(path,s.count(old),old)
    p.write_text(s.replace(old,new))
def append(path,extra):
    with (src/path).open('a') as f:f.write('\n'+extra+'\n')
def ins(path,anchor,what,n=1):
    replace(path,anchor,anchor+what,n)
def before(path,anchor,what,n=1):
    replace(path,anchor,what+anchor,n)
append('lib.rs','pub mod diag;')
(src/'diag.rs').write_text((here/'trace.rs').read_text().replace('EXTRA','",alias=0,quads=0"' if legacy else 'format!(",alias={},quads={}",g.normalized.is_some() as u8,g.quads.is_some() as u8)'))
(root/'examples').mkdir(exist_ok=True)
(root/'examples'/'diag.rs').write_text('fn main(){matcher_rs::diag::run();}\n')
append('search/mod.rs','''
impl Index {
    pub(crate) fn diag_name(&self)->String{
        match self{
            Self::Literal{..}=>"literal".into(),
            Self::Automaton{index,start,..}=>{
                let tag=match start{Start::Any=>"any",Start::NonAscii=>"unicode",Start::Shared(_)=>"shared"};
                match index{
                    Backend::Dfa(d)=>format!("dfa-{tag}-{}-{}",d.filtered() as u8,d.diag_bytes()),
                    Backend::General(d)=>format!("general-{tag}-{}-{}",d.filtered() as u8,d.diag_bytes()),
                }
            }
            Self::Prefix(p)=>format!("prefix-{}",p.skip.is_some() as u8),
            Self::Bytewise(_)=>"bytewise".into(),
            Self::Charwise(c)=>{
                use double_array::CharStart;
                match &c.start{CharStart::Any=>"any",CharStart::NonAscii=>"unicode",CharStart::Leads(_)=>"leads",CharStart::Pair(_)=>"pair",CharStart::Suffix(_)=>"suffix"}.to_string()
            }
        }
    }
}''')
append('search/dense.rs','impl<const G:bool> Table<G> { pub(super) fn diag_bytes(&self)->usize {self.rows.len()*4 + self.blocks.len()*32} }')
p='query/position.rs'
ins(p,'if let Some(group) = self.joint_fold().or_else(|| self.remapped()) {','crate::diag::n("joined",1);')
ins(p,'if group.requires_non_ascii && text.is_ascii() {','crate::diag::n("reject",1);')
ins(p,'if matches!(goal, Goal::Witness) && text.len() > WITNESS_PREFIX {','crate::diag::n("separate",1);')
ins(p,'let witness = !RETIRE && matches!(goal, Goal::Witness);','crate::diag::n("fold",1);crate::diag::n("retire",RETIRE as usize);')
before(p,'let found = group.index.evidence(&view.text, witness, |pattern, span| {' if legacy else 'let record = |pattern: usize, span: Range<usize>| {','crate::diag::n("view",view.text.len());crate::diag::n("project",matches!(view.text,Cow::Owned(_))as usize);')
before(p,'if RETIRE && scratch.patterns.contains(pattern) {','crate::diag::n("hit",1);')
ins(p,'if RETIRE && scratch.patterns.contains(pattern) {','crate::diag::n("retired",1);')
ins(p,'for target in &*group.targets[pattern] {','crate::diag::n("target",1);',-1)
ins(p,'if changed {\n                            complete = false;','crate::diag::n("wrongraw",1);')
before(p,'complete &= target.threshold == 1;','crate::diag::n("passed",1);')
if not legacy:
    before(p,'let Some(cut) = self.scan_normalized(index, group, text, scratch, goal)? else {','crate::diag::n("alias",1);')
    ins(p,'debug_assert!(!prefix);','crate::diag::n("retry",1);crate::diag::n("cut",cut);')
    ins(p,'index.scan(text, |pattern, span| {','crate::diag::n("aliashit",1);')
    ins('search/quads.rs','let mut work = 0usize;','crate::diag::n("quads",1);')
    ins('search/quads.rs','if work > 6 + i / 12 {','crate::diag::n("quadfallback",1);')
    ins('search/quads.rs','work += 1;','crate::diag::n("quadverify",1);')
p='search/xor.rs'
ins(p,'let mut advance = |label: u32, end| {','crate::diag::n(if SCALAR{"scalar"}else{"byte"},1);crate::diag::n("zero",(label==0)as usize);crate::diag::n("root",(label>0&&label<=self.initials)as usize);')
ins(p,'let target = if label <= self.initials { label } else { 0 };','crate::diag::n("nonzero",1);')
ins(p,'if next.parent == state {','crate::diag::n("child",1);')
ins(p,'state = node.fail;\n                if state == 0 {','crate::diag::n("failroot",1);')
p='search/mod.rs'
ins(p,'if let Some(skip) = &self.skip {','crate::diag::n("pskip",1);')
ins(p,'let Some(start) = skip.offset(text) else {','crate::diag::n("preject",1);')
before(p,'self.index.visit(self.patterns(), &text[base..], |id, r| {','crate::diag::n("prefix",1);crate::diag::n("pbytes",text.len()-base);')
p='search/prefix.rs'
ins(p,'let probe = |b: &[u8]| {','crate::diag::n("pcheck",1);')
ins(p,'let mut verify = |pos: usize, key: usize, tags: u8| {','crate::diag::n("pverify",1);')
ins(p,'while link != 0 {','crate::diag::n("pcmp",1);',-1)
p='search/dense.rs'
ins(p,'pub(super) fn advance(&mut self, b: u8) -> State {','crate::diag::n("dfa",1);')
ins(p,'pub(super) fn candidate(&self, bytes: &[u8]) -> Option<usize> {','crate::diag::n("filter",1);')
p='search/lanes.rs'
ins(p,'if !early && let Some(blocks) = self.blocks(text, true) {','crate::diag::n("buffer",1);')
ins(p,'ControlFlow::Break(Stop::Replay(done)) => {','crate::diag::n("replay",1);crate::diag::n("replaybytes",bytes.len()-done);')
ins(p,'let mut cursors = [dfa.cursor(); N];','crate::diag::n(if N==6{"lanes6"}else{"lanes4"},1);')
ins(p,'if matched {\n            hit(&states, step)?;','crate::diag::n("lanematch",1);')
p='query/scratch.rs'
ins(p,'if count.reached(self.view_epoch, limit) {','crate::diag::n("saturated",1);')
ins(p,'if !self.proved.mark_growing(fact) {','crate::diag::n("duplicate",1);')
ins(p,'if self.value >= threshold {','crate::diag::n("maxed",1);')
p='search/double_array.rs'
ins(p,'let Some((base, suffix)) = self.scan_suffix(text) else {','crate::diag::n("sreject",1);')
before(p,'self.index\n            .occurrences(suffix','crate::diag::n("sbytes",suffix.len());')
