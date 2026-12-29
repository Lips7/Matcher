# Run from detached repo, after applying extended.patch
from pathlib import Path
def sub(path,old,new):
    p=Path('matcher_rs/src')/path;s=p.read_text();assert s.count(old)==1,(old,s.count(old));p.write_text(s.replace(old,new))
sub('compiler/plain.rs','let full = if direct {','let full = if direct && std::env::var_os("FOOT_NO_FULL").is_none() {')
p='search/xor.rs'
sub(p,'    reports: Vec<Report>,','''    reports: Vec<Report>,
    compact: Vec<u16>,
    pitch: u32,
''')
sub(p,'        let nodes = &trie.nodes;', '''        let mode=std::env::var("FOOT_ROW").unwrap_or_default();
        if mode=="sparse" {return None}
        let nodes = &trie.nodes;''')
sub(p,'        Some(Box::new(Self { cells, reports }))','''        // Test-only A/B switch, construction only. Initial dense eligibility unchanged.
        let mut pitch=0;
        let mut compact=Vec::new();
        if mode=="short" || mode=="stripe" {
            let rows=size/stride;
            let stripe=mode=="stripe";
            let units=if stripe {4} else {stride.div_ceil(16)};
            let index=|row:usize, label:usize| {
                if stripe {row*4 + (label/4)*(rows*4)+label%4}
                else {row*units*16 + label}
            };
            let encode=|row:u32| (row as usize/stride * units)as u32;
            if rows*units<=0xc000 && reports.len()<=0x4000 {
                compact=vec![0;index(rows-1,stride-1)+1];
                for (i,v) in cells.iter().copied().enumerate(){
                    compact[index(i/stride,i%stride)]= if (v as i32)<0 {v as u16} else {encode(v) as u16};
                }
                for r in &mut reports {r.row=encode(r.row);}
                pitch=if stripe {(rows*4) as u32} else {0};
                cells=Vec::new();
            }
        }
        Some(Box::new(Self { cells, reports, compact, pitch }))''')
sub(p, '        let mut state = 0;\n        for (at, ch) in text.char_indices() {','''        if !self.compact.is_empty() {
            if self.pitch>0 {return self.small::<S, ALIAS, true, B>(trie,text,visit);}
            return self.small::<S, ALIAS, false, B>(trie,text,visit);
        }
        let mut state = 0;
        for (at, ch) in text.char_indices() {''')
sub(p,'struct Edge {','''impl Rows {
    #[inline(never)]
    fn small<const S: bool, const ALIAS: bool, const STRIPE:bool, B>(
        &self,
        trie: &Trie<S>,
        text: &str,
        mut visit: impl FnMut(u32, u32, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut state = 0;
        for (at, ch) in text.char_indices() {
            let label = if let Some(&v) = trie.labels.get(ch as usize) {
                v
            } else if ALIAS && crate::views::normalized_scalar(ch).is_some() {
                PROJECT
            } else {
                0
            };
            if ALIAS && label == PROJECT {
                return visit(NONE, NONE, at);
            }
            let label=label as u32;
            let idx = if STRIPE { state + (label/4)*self.pitch + label%4 } else {state*16 + label};
            state = self.compact[idx as usize] as u32;
            if state>=0xc000 {
                let report = &self.reports[(!state as u16) as usize];
                visit(report.state, report.output, at + ch.len_utf8())?;
                state = report.row;
            }
        }
        ControlFlow::Continue(())
    }
}
struct Edge {''')
