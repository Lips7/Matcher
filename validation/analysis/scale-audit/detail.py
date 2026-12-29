# Second pass for distribution of dense filter behavior and map lookups.
from pathlib import Path
import shutil
root=Path(__file__).resolve().parent
src=root.parent/'scale-inspect/matcher_rs/src'
def sub(file,anchor,repl):
 p=src/file;text=p.read_text()
 assert text.count(anchor)==1,(file,anchor,text.count(anchor))
 p.write_text(text.replace(anchor,repl))
def ins(file,anchor,tick):
 sub(file,anchor,anchor+'\ncrate::compiler::scale_audit::event('+tick+');\n')
d='search/dense.rs'
ins(d,'if self.common_candidates(rest) {','23,1')
ins(d,'let mut resume = start;\n        while pos < bytes.len() {','24,1')
ins(d,'if cursor.state == 0 && (!REWIND || pos >= resume) {','25,1')
ins(d,'let mut resume = start;','26,1')
ins('views/projection.rs','let last = self.spans.partition_point(|span| span.view_end < range.end);','27,1')
ins('query/position.rs','let identity = view.has_identity_offsets();','28,usize::from(!identity)')
sub(d,'pub(super) fn audit_bytes(&self)->usize {self.rows.len()*4 + self.blocks.len()*32}', '''pub(super) fn audit_bytes(&self)->String {format!("{}\\t{:x?}\\t{}",self.rows.len()*4 + self.blocks.len()*32,self.needles,self.rewind)}''')
sub('search/mod.rs','{}\\t-\\t0\\t0','{}\\t-\\t0\\t0\\t-\\t0')
sub('compiler/scale_audit.rs',r'filtered\tbytes\tmasks',r'filtered\tbytes\tneedles\trewind\tmasks')
sub('compiler/scale_audit.rs',r'combined_view\tremapped_index',r'combined_view\tremapped_index\tordered\tprobe_steps\tprobes\tprobe_scans\tmapped_hit\tnonidentity_offsets')
sub('compiler/scale_audit.rs',r'uses\tlimits',r'uses\tlimits\tchanged_raw_keys')
sub('compiler/scale_audit.rs',r'g.limits.len())',r'''format!("{}\t{}",g.limits.len(),g.raw_words.iter().flatten().filter(|s|Transform::NORMALIZE.apply(s)!=***s).count()))''')
p=src/'compiler/scale_audit.rs'
p.write_text(p.read_text().replace(';23]', ';29]').replace('Transform::NORMALIZE.apply(s)!=***s','Transform::NORMALIZE.apply(s).as_ref()!=s.as_ref()'))
