from pathlib import Path
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text()
s=s.replace('    inherited_heads: u64,','    inherited_heads: u64,\n    duo: Option<Box<Duo>>,')
s=s.replace('        Some(Self {\n            classes,', '''        let duo = if !GENERAL && starts.is_empty() && storage.len() <= (4 << 20) / width {
            Some(Box::new(Duo::build(&storage, hi, width, &classes)))
        } else {None};
        Some(Self {
            duo,
            classes,''')
s+="""
struct Duo {
    map: Vec<u16>,
    table: Vec<u32>,
    width: u32,
    end: u32,
}

impl Duo {
    fn build(rows:&[u32], end:usize, w:usize, classes:&[u16;256])->Self {
        let map=(0..65536).map(|p|{
            let [a,b]=(p as u16).to_ne_bytes();
            ((classes[a as usize] as usize/4)*w+classes[b as usize] as usize/4) as u16
        }).collect();
        let mut table=Vec::with_capacity(rows.len()*w);
        for &s in rows {
            if s as usize >= end {table.extend(std::iter::repeat_n(s*w as u32,w));}
            else {table.extend(rows[s as usize..][..w].iter().map(|x|x*w as u32));}
        }
        Self {map, table,width:w as u32,end:(end*w) as u32}
    }
}

impl Dfa {
    #[inline(never)]
    pub(super) fn pair_id(&self, input:&[u8]) -> Option<Option<usize>> {
        let duo=self.duo.as_ref()?;
        let (chunks,rest)=input.as_chunks::<2>();
        let mut state=0;
        for chunk in chunks {
            let c=duo.map[u16::from_ne_bytes(*chunk) as usize];
            state=duo.table[state as usize+c as usize];
            if state>=duo.end {return Some(Some(self.longest(state/duo.width)));}
        }
        if let [b]=rest {
            let s=self.next_state(state/duo.width,*b);
            if self.is_match(s){return Some(Some(self.longest(s)));}
        }
        Some(None)
    }
}
"""
assert '            duo,' in s
p.write_text(s)
p=Path('matcher_rs/src/search/first.rs')
s=p.read_text().replace('        self.witness_tail(bytes, 0)','''        if let Some(r)=dfa.pair_id(bytes){return r;}
        self.witness_tail(bytes, 0)''')
p.write_text(s)
