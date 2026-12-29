// Work-only test instrumentation. Build each mixed fixture once and toggle
// just the new branch. Per-document output IDs must agree as multisets.
use std::{cell::Cell, fs, path::Path, io::Write};
use crate::{compiler::{Compiled,RuleSpec},RuleKind, Transform};
thread_local! {
 static USE:Cell<bool>= const { Cell::new(false) };
 static COUNTS:Cell<[usize;10]>= const { Cell::new([0;10]) };
}
pub(super) fn event(k:usize){COUNTS.with(|a|{let mut v=a.get();v[k]+=1;a.set(v)});}
pub(super) fn use_route()->bool { event(0); USE.get() }
#[test]
fn compare() {
 let base=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
 let mut dst=fs::File::create(base.join("noview-audit.tsv")).unwrap();
 writeln!(dst,"suite\tfixture\trules\tjoined\tkeys\tremap\tascii_folded\tquads\tpresence\tuncounted\tdocs\tchanged\tids\teligible\torig_hits\torig_raw\torig_mapped\tids_hits\tids_seen\tguarded_hits\tremain_hits\tremain_mapped\tremain_raw").unwrap();
 let mut total=0;let mut active=0;
 for (suite,rel) in [("scale","../third/scale/data"),("cooccur","../next/cooccur/data"),("blind","blind2/data"),("extra","../main/extra/data"),("fresh","../../flow/data")]{
  let b=base.join(rel).join("external");
  for row in fs::read_to_string(b.join("index.tsv")).unwrap().lines(){
   let spec:Vec<_>=row.split_whitespace().collect(); if spec[1]!="mixed"{continue}
   let key=spec[0];
   let words=fs::read_to_string(b.join(format!("{key}.rules"))).unwrap();
   let docs=fs::read_to_string(b.join(format!("{key}.docs"))).unwrap();
   let c=Compiled::build(words.lines().enumerate().map(|(id,t)|RuleSpec{id:id as u32,kind:RuleKind::Expression,transform:if id%2==0 {Transform::NONE}else{Transform::NORMALIZE},text:t.into()}).collect()).unwrap();
   let mut nums=[0;12];
   for (i,text) in docs.lines().enumerate() {
    let mut a=vec![];let mut b=vec![];
    USE.set(false);COUNTS.set([0;10]);
    c.append_match_ids(text,&mut a);
    let old=COUNTS.replace([0;10]);
    USE.set(true);
    c.append_match_ids(text,&mut b);
    let new=COUNTS.replace([0;10]);
    a.sort_unstable();b.sort_unstable();assert_eq!(a,b,"{suite} {key} {i}");
    assert_eq!(old[0],new[0]);
    total+=1;active+=new[0];
    for (n,x) in nums.iter_mut().zip([usize::from(Transform::NORMALIZE.apply(text)!=text), a.len(),new[0],old[1],old[2],old[3],new[4],new[5],new[6],new[1],new[3],new[2]]){*n+=x;}
   }
   write!(dst,"{suite}\t{key}\t{}\t",words.lines().count()).unwrap();
   if let Some(g)=c.joint_fold().or_else(||c.combined_index()){
    write!(dst,"1\t{}\t{}\t{}\t{}\t{}\t{}",g.literal_count(),u8::from(!g.raw_words.is_empty()),g.ascii_folded as u8,g.quads.is_some() as u8,g.presence_only as u8,g.uncounted as u8).unwrap();
   }else{write!(dst,"0\t0\t0\t0\t0\t0\t0").unwrap();}
   write!(dst,"\t{}",docs.lines().count()).unwrap();
   for n in nums{write!(dst,"\t{n}").unwrap();}writeln!(dst).unwrap();
  }
 }
 println!("Route active {active} / {total} document ID comparisons");
}
