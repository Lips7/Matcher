from pathlib import Path
p=Path("matcher_rs/src/search/dense.rs")
s=p.read_text()
a=s.index('        let (chunks,rest)=input.as_chunks')
p.write_text(s[:a]+'''        const N:usize=6;
        let stride=input.len().saturating_sub(self.max_pattern_len()-1)/N;
        let len=input.len()-(N-1)*stride;
        let lanes:[&[[u8;2]];N]=std::array::from_fn(|i|input[i*stride..][..len].as_chunks::<2>().0);
        let mut states=[0;N];
        for k in 0..len/2 {
            let mut matched=false;
            for lane in 0..N {
                let c=duo.map[u16::from_ne_bytes(lanes[lane][k]) as usize];
                let state=duo.table[states[lane] as usize+c as usize];
                states[lane]=state;
                matched|=state>=duo.end;
            }
            if matched {return Some(Some(self.longest(states.into_iter().find(|s|*s>=duo.end).unwrap()/duo.width)));}
        }
        if len%2==1 {
            for lane in 0..N {
                let s=self.next_state(states[lane]/duo.width,input[lane*stride+len-1]);
                if self.is_match(s){return Some(Some(self.longest(s)));}
            }
        }
        Some(None)
    }
}
''')
