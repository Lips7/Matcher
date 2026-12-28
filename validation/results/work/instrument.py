"""Only on a disposable validation checkout. Never time a counting binary."""
from pathlib import Path
root=Path('matcher_rs')
columns='vector_scans blocks partial_blocks emitted_starts window_checks window_buckets entries fallbacks fallback_span dfa_probes prefix_groups lead_masks tags sampled folds fold_bytes copied_input reported_events nominees wakeups notices accepted positions'.split()
def bump(column,n=1):
    return f'crate::meter::add({columns.index(column)},{n}); '
def edit(file,pairs):
    path=root/file
    s=path.read_text()
    for a,b in pairs:
        if a not in s:raise ValueError((file,a))
        s=s.replace(a,b)
    path.write_text(s)
def after(key,col):
    return key,key+bump(col)
def before(key,col):
    return key,bump(col)+key
with (root/'src/lib.rs').open('a') as out:
    out.write("""
#[allow(missing_docs)]
pub mod meter {
    use std::sync::atomic::{AtomicU64,Ordering::Relaxed};
    static COUNTS:[AtomicU64;NC]=[const {AtomicU64::new(0)};NC];
    pub fn add(i:usize,n:usize){COUNTS[i].fetch_add(n as u64, Relaxed);}
    pub fn read()->[u64;NC]{std::array::from_fn(|i|COUNTS[i].swap(0, Relaxed))}
}
""".replace('NC',str(len(columns))))
edit('benches/suite.rs',[('| "varied-holdout"\n            )','| "varied-holdout" | "external"\n            )')])
query='assert_eq!(trace_unit(run), expected);'
edit('benches/suite/runner.rs',[(query,'matcher_rs::meter::read(); '+query+'''
            eprint!("{suite}\\t{case}\\t{query}\\t{docs}\\t{proof:016x}");
            for value in matcher_rs::meter::read() { eprint!("\\t{value}"); }
            eprintln!();''')])
edit('src/search/first.rs',[after('fn probe_any(&self, text: &str) -> Option<usize> {','dfa_probes')])
edit('src/search/dense.rs',[before('if self.common_candidates(rest) {','sampled')])
simd='src/search/simd/mod.rs'
pairs=[('let size = V::LANES + P::EXTRA;',bump('vector_scans')+ 'let mut visit = |pos, flags| { '+bump('emitted_starts')+'visit(pos, flags) }; let size = V::LANES + P::EXTRA;'),
after('while pos + size <= bytes.len() {','blocks'),before('let base = bytes.len() - size;','blocks')]
if 'V::partial(' in (root/simd).read_text():
    pairs+=[before('v.visit(0, &mut visit)?;','blocks'),before('v.visit(0, &mut visit)?;','partial_blocks')]
edit(simd,pairs)
w='src/search/window.rs'
pairs=[after('fn candidate(&self, x: u32) -> bool {','window_checks'),after('fn bucket(&self, x: u32) -> &[Entry] {','window_buckets')]
# Include every actual visit to the entry verifier. A final 3-byte comparison
# outside the verifier is counted as a bucket access only.
if 'fn verify(&self, patterns:' in (root/w).read_text():
    pairs+=[before('let id = self.pattern as usize;', 'entries')]
else:
    pairs+=[before('let id = e.pattern as usize;', 'entries')]
for at in ['at','pos']:
    key=f'text.ceil_char_boundary({at}.saturating_sub(self.max_offset))'
    pairs+=[(key,'{let base='+key+';'+bump('fallbacks')+bump('fallback_span','text.len()-base')+'base}')]
edit(w,pairs)
p='src/search/prefix.rs'
needle='let mut mask = triple_starts('
edit(p,[before(needle,'lead_masks'),before('let keys = [0, 3, 6].map','prefix_groups'),after('fn tags_at(&self, hash: usize) -> u8 {','tags')])
pos="src/query/position.rs"
needle="let found = group.index.evidence(&view.text, witness, |pattern, span| {"
s=(root/pos).read_text()
assert s.count(needle)==1
edit(pos,[(needle,bump('folds')+bump('fold_bytes','input.len()')+'if matches!(view.text,Cow::Owned(_)){'+bump('copied_input','input.len()')+'}'+needle),
after('let found = group.index.evidence(&view.text, witness, |pattern, span| {','reported_events'),
before('scratch.record_position(target, &source);','positions')])
scratch="src/query/scratch.rs"
s=(root/scratch).read_text()
pairs=[before('if !self.proved.mark_growing(fact)', 'notices'), before('self.nominations.push(fact);','nominees')]
if 'self.waiting' in s:
    pairs.append(before('return ControlFlow::Break(id);', 'accepted'))
    if 'let Some(&id) = self.waiting.get(fact)' in s:
        pairs.append(after('let Some(&id) = self.waiting.get(fact) {','wakeups'))
    elif 'if missing == fact {' in s:
        pairs.append(after('if missing == fact {','wakeups'))
    else: raise ValueError("Check the witness implementation")
else:
    pairs.append(before('return ControlFlow::Break(id);', 'accepted'))
edit(scratch,pairs)
print('suite','case','query','units','proof',*columns,sep='\t')
