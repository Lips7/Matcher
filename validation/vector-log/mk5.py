from pathlib import Path
src=Path('matcher_rs/src')
def edit(path,old,new,count=1):
 p=src/path;t=p.read_text()
 assert old in t
 p.write_text(t.replace(old,new,count))
f=open(__file__.replace('mk5','mk1')).read()
exec(f.split("replace('compiler/plain.rs',")[0]+f[f.index('replace("search/filter.rs",'):f.index('replace("search/batch.rs",')])
edit('compiler/plain.rs', """    pub(crate) fn batch_dfa(&self)""", """    pub(crate) fn batch_skip(&self, bytes: &[u8]) -> usize {
        match &self.scan {
            PlainIndex::Small(f) => f.skip(bytes),
            _ => self.windows.as_ref().map_or(0, |w| w.skip(bytes)),
        }
    }

    pub(crate) fn batch_dfa(&self)""")
edit('query/batch.rs','let Some((_, batch)) = eligible::<0>', 'let Some((rules, batch)) = eligible::<0>')
edit('query/batch.rs','batch.first(texts, output,', 'batch.first(texts, output, |bytes| rules.batch_skip(bytes),',2)
edit('search/batch.rs',"""fn prepare_witnesses(dfa: &Dfa,""", """fn prepare_witnesses(dfa: &Dfa, skip: impl Fn(&[u8])->usize,""")
edit('search/batch.rs',"""        *rest = dfa.witness_suffix(rest, probe);""", """        let tail = &rest[probe - (dfa.max_pattern_len() - 1)..];
        let tail = &tail[skip(tail)..];
        *rest = if dfa.can_split(tail.len()) { dfa.witness_suffix(tail, 0) } else { tail };""")
edit('search/batch.rs',"""self.scan::<true>(texts, ""","""self.scan::<true>(texts, |_| 0, """,2)
edit('search/batch.rs',"""output: &mut [T], result:""","""output: &mut [T], skip: impl Fn(&[u8])->usize, result:""")
edit('search/batch.rs',"""self.scan::<false>(texts, ""","""self.scan::<false>(texts, skip, """)
edit('search/batch.rs',"""        mut hit: impl FnMut(usize, usize, &Dfa, State""","""        skip: impl Fn(&[u8]) -> usize,
        mut hit: impl FnMut(usize, usize, &Dfa, State""")
edit('search/batch.rs',"""prepare_witnesses(dfa, &mut cursors""","""prepare_witnesses(dfa, skip, &mut cursors""")
for path in ['search/window.rs','search/filter.rs']:
 edit(path,"pub(super) fn skip","pub(crate) fn skip")
