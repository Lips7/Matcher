// Test-only diagnostic interface, never used inside the timed executables.
use crate::{Matcher,Transform};
use std::{cell::RefCell,collections::BTreeMap,path::PathBuf};
thread_local! {static EVENTS: RefCell<BTreeMap<&'static str,usize>> = RefCell::new(BTreeMap::new());}
pub(crate) fn n(event:&'static str,count:usize) {
    EVENTS.with_borrow_mut(|e|*e.entry(event).or_default()+=count);
}
fn clear(){EVENTS.with_borrow_mut(|e|e.clear());}
fn labels()->String{
    EVENTS.with_borrow(|e|e.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))
}
pub fn run() {
    let root=PathBuf::from(std::env::var("MATCHER_BENCH_DATA").unwrap()).join("external");
    let read=|path:&str|std::fs::read_to_string(root.join(path)).unwrap();
    let names:Vec<_>=std::env::args().skip(1).collect();
    println!("case\tapi\trow\tbytes\tchars\tchanged\tresults\tplan\tdetail\tkeys\tmaxlen\tflags\tcounts");
    for line in read("index.tsv").lines(){
        let row:Vec<_>=line.split('\t').collect();
        let [case,family,_,_]=row[..] else{panic!()};
        if !names.iter().any(|s| case.contains(s)){continue;}
        if !matches!(family,"mixed"|"expression"){continue;}
        let rules=read(&format!("{case}.rules"));
        let inputs=read(&format!("{case}.docs"));
        let mut b=Matcher::builder();
        for (i,w) in rules.lines().enumerate(){
            let p=if family=="mixed"&&i%2==1{Transform::NORMALIZE}else{Transform::NONE};
            b=b.add_expression(i as u32,p,w);
        }
        let m=b.build().unwrap();
        let c=&*m.compiled;
        let (plan,g)=if let Some(g)=c.joint_fold(){("stable",g)}else if let Some(g)=c.remapped(){("remap",g)}else{("separate",&c.groups[0])};
        let detail=g.index.diag_name();
        let flags=format!("ascii={},mandatory={},uncounted={},presence={},early={},limits={},rawslots={},stored={}{}",g.ascii_folded as u8,g.requires_non_ascii as u8,g.uncounted as u8,g.presence_only as u8,g.early_witness as u8,g.limits.len(),g.raw_words.len(),g.raw_words.iter().filter(|x|x.is_some()).count(),EXTRA);
        let mut ids=Vec::new();
        let mut all=Vec::new();
        for (row,t) in inputs.lines().enumerate(){
            let changed=(Transform::NORMALIZE.apply(t)!=t)as u8;
            for api in ["is_match","match_ids_into","find","find_all_into"]{
                clear();
                let hits=match api{
                    "is_match"=>m.is_match(t) as usize,
                    "match_ids_into"=>{m.match_ids_into(t,&mut ids);ids.len()},
                    "find"=>m.find(t).is_some() as usize,
                    _=>{m.find_all_into(t,&mut all);all.len()},
                };
                let counts=labels();
                println!("{case}\t{api}\t{row}\t{}\t{}\t{changed}\t{hits}\t{plan}\t{detail}\t{}\t{}\t{flags}\t{counts}",t.len(),t.chars().count(),g.targets.len(),g.index.max_pattern_len());
            }
        }
    }
}
