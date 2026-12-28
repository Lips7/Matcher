from pathlib import Path
import sys
mode=int(sys.argv[1])
src=Path('matcher_rs/src')
base=Path('/workspace/scratch/flow/shared')/src
p=(base/'search/batch.rs').read_text()
p=p.replace('    fn scan<\'a, const ORDERED: bool>(','''    fn scan<'a, const ORDERED: bool, const CAP: usize>(''')
p=p.replace('self.scan::<true>', 'self.scan::<true, 0>').replace('self.scan::<false>', 'self.scan::<false, 0>')
p=p.replace('                let text = if self.skip_ascii {','''                if CAP != 0 { return Some((id, &text.as_bytes()[..CAP.min(text.len())])); }
                let text = if self.skip_ascii {''')
p=p.replace('                    if !ORDERED {','                    if !ORDERED && CAP == 0 {')
p=p.replace('if !ORDERED && pos == PROBE','if !ORDERED && CAP == 0 && pos == PROBE')
a=p.index('    pub(crate) fn exists')
p=p[:a]+'''    pub(crate) fn capped<T: Copy>(
        &self, texts:&[&str], output:&mut [T],
        mut found:impl FnMut(T)->bool,
        mut result:impl FnMut(usize)->T,
        mut finish:impl FnMut(&str)->Option<usize>,
    ){
        const CAP:usize=CAPVALUE;
        self.scan::<false, CAP>(texts,||None,|_,id, dfa,state,_|{
            output[id]=result(dfa.longest(state));
            true
        });
        let done = CAP.saturating_sub(self.dfa.max_pattern_len()-1);
        for (text, y) in texts.iter().zip(output) {
            if text.len()>CAP && !found(*y) && let Some(pattern)=finish(&text[text.ceil_char_boundary(done)..]){
                *y=result(pattern);
            }
        }
    }
'''.replace('CAPVALUE',str(16 if mode==1 else 64))+p[a:]
(src/'search/batch.rs').write_text(p)
p=(base/'query/batch.rs').read_text().replace('    batch.exists(texts, output, || rules.batch_filter());','''    if rules.batch_filter().is_some() {
        return batch.capped(texts,output,|b|b,|_|true,|s|rules.any_pattern(s))
    }
    batch.exists(texts, output, || rules.batch_filter());''').replace('    batch.first(\n','''    if rules.batch_filter().is_some() {
        return batch.capped(texts,output,|b|b.is_some(),|i|Some(rules.id(i)),|s|rules.any_pattern(s))
    }
    batch.first(
''',1)
(src/'query/batch.rs').write_text(p)
p=(base/'query/literals/plain.rs').read_text().replace('    fn any_pattern(', '    pub(crate) fn any_pattern(')
(src/'query/literals/plain.rs').write_text(p)
p=(base/'compiler/plain.rs').read_text().replace('long && matches!(goal, WindowGoal::Any)', 'long && matches!(goal, WindowGoal::Any) && !windows.vectorized()')
(src/'compiler/plain.rs').write_text(p)
