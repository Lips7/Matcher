// Aggregate-only, test-only tracing. A row is the incoming DFA state;
// offset is the exact index read, no UTF-8 corpus bytes or terms recorded.
use crate::{Matcher, Transform, compiler::PlainIndex};
use std::{cell::RefCell,collections::HashSet,path::PathBuf};
#[derive(Default)]
struct Counts{
    walk:usize,full:usize,lanes:usize,dfa:usize,chars:usize,
    bytes:usize,zero:usize,roots:usize,last_zero:bool,zero_miss:usize,accept:usize,hits:usize,fail:usize,fetch:usize,
    lines:HashSet<usize>, pages:HashSet<usize>, reports:HashSet<usize>,
    rows:HashSet<usize>, offsets:HashSet<usize>, row_max:usize,
}
struct Cache{
    sets:Vec<Vec<usize>>,
    misses:usize, pages:HashSet<usize>,lines:HashSet<usize>,rows:HashSet<usize>,offsets:HashSet<usize>,
}
impl Cache{
    fn new()->Self{Self{sets:vec![Vec::new();64],misses:0,pages:HashSet::new(),lines:HashSet::new(),rows:HashSet::new(),offsets:HashSet::new()}}
    fn touch(&mut self,address:usize){
        let l=address/64;
        self.lines.insert(l);self.pages.insert(address/4096);
        let set=&mut self.sets[l%64];
        if let Some(i)=set.iter().position(|&v|v==l){set.remove(i);}
        else {self.misses+=1; if set.len()==8{set.remove(0);}}
        set.push(l);
    }
}
thread_local! {
    static COUNTS:RefCell<Counts>=RefCell::new(Counts::default());
    static CACHE:RefCell<Cache>=RefCell::new(Cache::new());
}
pub(crate) fn event(what:&str){COUNTS.with_borrow_mut(|c|match what{
    "walk"=>c.walk+=1,"full"=>c.full+=1,"lanes"=>c.lanes+=1,"byte"=>c.dfa+=1,
    "accept"=>c.accept+=1,"hit"=>c.hits+=1,"fail"=>c.fail+=1,
    _=>panic!()
});}
pub(crate) fn report(i:usize){COUNTS.with_borrow_mut(|c|{c.accept+=1;c.reports.insert(i);});}
pub(crate) fn step(row:u32,label:u32,bytes:usize){
    COUNTS.with_borrow_mut(|c|{
        c.chars+=1;c.bytes+=bytes;c.last_zero=label==0;c.zero+=usize::from(label==0);
        c.roots+=usize::from(row==0);c.rows.insert(row as usize);
        c.row_max=c.row_max.max(row as usize);
    });
    CACHE.with_borrow_mut(|c|{c.rows.insert(row as usize);});
}
pub(crate) fn fetch<T>(table:&[T],offset:usize){
    let addr=table.as_ptr().wrapping_add(offset) as usize;
    COUNTS.with_borrow_mut(|c|{
        c.fetch+=1;c.offsets.insert(offset);
        c.lines.insert(addr/64);c.pages.insert(addr/4096);
    });
    let miss=CACHE.with_borrow_mut(|c|{let n=c.misses;c.touch(addr);c.offsets.insert(offset);c.misses-n}); COUNTS.with_borrow_mut(|c|if c.last_zero{c.zero_miss+=miss;});
}
pub fn run(){
    let root=PathBuf::from(std::env::var("MATCHER_BENCH_DATA").unwrap()).join("external");
    let read=|path:&str|std::fs::read_to_string(root.join(path)).unwrap();
    let names:Vec<_>=std::env::args().skip(1).collect();
    println!("case\tapi\tdoc\tsize\tchars\tresults\tsig\tindex\tfull_table\tstride\tnrows\ttable_bytes\treports\twalk\tfull\tlanes\tbyte_dfa\tsteps\tbytes\tzero\troot\taccept\thits\tfail\tloads\trows\toffsets\tlines\tpages\tunique_reports\tmax_row_offset\tzero_miss\tlru_miss\ttotal_rows\ttotal_offsets\ttotal_lines\ttotal_pages");
    for line in read("index.tsv").lines() {
        let row:Vec<_>=line.split('\t').collect();
        let [case,family,docs,size]=row[..] else{panic!()};
        if !names.is_empty() && !names.iter().any(|s| case.contains(s)){continue;}
        if family!="literal"{continue;}
        let rules=read(&format!("{case}.rules"));
        let inputs=read(&format!("{case}.docs"));
        assert_eq!(rules.lines().count(),size.parse::<usize>().unwrap());
        assert_eq!(inputs.lines().count(),docs.parse::<usize>().unwrap());
        let mut b=Matcher::builder();
        for (i,w) in rules.lines().enumerate(){b=b.add_literal(i as u32,Transform::NONE,w);}
        let m=b.build().unwrap();
        let plain=m.compiled.plain_rules().unwrap();
        let (plan,full,stride,nrows,table,reports)=match &plain.scan{
            PlainIndex::Search{index,full,..}=>{
                let (plan,stride,nrows,table,reports)=index.trace();
                (plan,full.as_ref().map_or(0,|d|d.trace().3),stride,nrows,table,reports)
            },
            k=>(match k{ PlainIndex::Prefix(_)=>"prefix",PlainIndex::Small(_)=>"small",PlainIndex::Split(_)=>"split", _=>panic!()}.to_owned(),0,0,0,0,0),
        };
        let mut all=Vec::new();
        for api in ["is_match","find_all_into"]{
            CACHE.with_borrow_mut(|c|*c=Cache::new());
            for pass in 0..2{for (doc,t) in inputs.lines().enumerate(){
                COUNTS.with_borrow_mut(|c|*c=Counts::default());
                CACHE.with_borrow_mut(|c|c.misses=0);
                let (results,sig)=if api=="is_match"{(m.is_match(t) as usize,0)}else{
                    m.find_all_into(t,&mut all);all.sort_unstable_by_key(|h|(h.id,h.start,h.end));
                    let mut sig=0u64;
                    for h in &all {
                        for v in [u64::from(h.id),h.start as u64,h.end as u64]{sig=sig.wrapping_mul(1000003).wrapping_add(v)}
                    }
                    (all.len(),sig)
                };
                if pass==0{continue;}
                print!("{case}\t{api}\t{doc}\t{}\t{}\t{results}\t{sig:x}\t{plan}\t{full}\t{stride}\t{nrows}\t{table}\t{reports}",t.len(),t.chars().count());
                COUNTS.with_borrow(|c|for v in [c.walk,c.full,c.lanes,c.dfa,c.chars,c.bytes,c.zero,c.roots,c.accept,c.hits,c.fail,c.fetch,c.rows.len(),c.offsets.len(),c.lines.len(),c.pages.len(),c.reports.len(),c.row_max,c.zero_miss]{print!("\t{v}")});
                CACHE.with_borrow(|c|println!("\t{}\t{}\t{}\t{}\t{}",c.misses,c.rows.len(),c.offsets.len(),c.lines.len(),c.pages.len()));
            }}
        }
    }
}
