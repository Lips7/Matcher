// Untimed test-only inspection. Parent module is compiler.
use super::{Compiled,Group,InputPlan,RuleSpec,Scope};
use crate::{RuleKind,Transform};
use std::{cell::Cell,fs,io::Write,path::Path};
pub(crate) static SEPARATE: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
thread_local! { static OBS: Cell<[usize;23]> = const {Cell::new([0;23])}; }
pub(crate) fn event(k:usize,x:usize) {OBS.with(|o|{let mut z=o.get();z[k]+=x;o.set(z)});}
fn take()->[usize;23]{ OBS.with(|o|o.replace([0;23])) }
fn build(words:&str,old:bool)->Compiled{
 SEPARATE.store(old,std::sync::atomic::Ordering::Relaxed);
 let specs=words.lines().enumerate().map(|(i,w)|RuleSpec{id:i as u32,kind:RuleKind::Expression,transform:if i%2==0 {Transform::NONE}else{Transform::NORMALIZE},text:w.into()}).collect();
 Compiled::build(specs).unwrap()
}
fn describe(g:&Group)->String {
 let raw_targets=g.targets.iter().flat_map(|xs|xs.iter()).filter(|x| x.scope==Scope::Raw).count();
 let uses=g.targets.iter().map(|xs|xs.len()).sum::<usize>();
 let q=match g.quads.as_deref(){None=>"none",Some(q) if q.sparse()=>"sparse",_=>"dense"};
 format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
 if g.pipeline.is_empty(){"none"}else{"normalize"},g.rules.len(),g.literal_count(),g.index.max_pattern_len(),
 g.index.audit_scale(),g.local_masks().is_some() as u8,g.local_anchors().is_some() as u8,g.presence_only as u8,
 g.uncounted as u8,g.early_witness as u8,q,g.ascii_folded as u8,g.requires_non_ascii as u8,g.normalization_check.unwrap_or(0),
 g.raw_words.len(),g.raw_words.iter().flatten().count(),g.normalized.is_some() as u8,raw_targets,uses,g.limits.len())
}
#[test]
fn inspect_all(){
 let base=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scale/data/external");
 let dst=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scale-audit");
 let mut plans=fs::File::create(dst.join("plans.tsv")).unwrap();
 let mut docs=fs::File::create(dst.join("docs.tsv")).unwrap();
 writeln!(plans,"case\tmode\tinput\tgroup\tpipeline\trules\tkeys\tmaxlen\tindex\tstart\tfiltered\tbytes\tmasks\tanchors\tpresence\tuncounted\tearly_witness\tquads\tfold\trequires_high\tbarrier\tremap_rows\traw_words\talias\traw_targets\tuses\tlimits").unwrap();
 writeln!(docs,"case\tmode\tdoc\tbytes\tchars\tchanged\twidthedit\tkeyedit\tascii\tids\tmasks\tmask_early\tmask_hit\tmask_vetoexit\tmask_yesexit\tids_blocks\tids_short\tids_scalar\tevidence_blocks\tevidence_scalar\tquads\tjoined\tfolded\taliased\tjoined_hit\taccepted\tchanged_raw\tnotify\tunique\tnominees\traw_check\tcombined_view\tremapped_index").unwrap();
 let mut rows=0;let mut cases=0;
 for line in fs::read_to_string(base.join("index.tsv")).unwrap().lines(){
  let spec:Vec<_>=line.split_whitespace().collect();let key=spec[0];
  let words=fs::read_to_string(base.join(format!("{key}.rules"))).unwrap();
  let data=fs::read_to_string(base.join(format!("{key}.docs"))).unwrap();
  assert_eq!(words.lines().count(),spec[3].parse::<usize>().unwrap());
  assert_eq!(data.lines().count(),spec[2].parse::<usize>().unwrap());
  let old=build(&words,true);let new=build(&words,false);
  assert!(old.joint_fold().is_none() && old.combined_index().is_none());
  for (label,c) in [("old",&old),("new",&new)]{
   let plan=match &c.input{InputPlan::Identity(_)=>"identity",InputPlan::Separate=>"separate",InputPlan::Combined(_)=>"combined",_=>"other"};
   for (i,g) in c.groups.iter().enumerate(){writeln!(plans,"{key}\t{label}\t{plan}\t{i}\t{}",describe(g)).unwrap();}
   if let Some(g)=c.combined_index(){writeln!(plans,"{key}\t{label}\t{plan}\tC\t{}",describe(g)).unwrap();}
  }
  for (i,text) in data.lines().enumerate(){
   let norm=Transform::NORMALIZE.apply(text);
   let changed=norm!=text;let width=norm.len()!=text.len();
   let edits=!crate::views::only_ascii_case_changes(text);
   let mut reference=Vec::new();
   for (label,c) in [("old",&old),("new",&new)]{
    let mut ids=vec![];take();
    c.append_match_ids(text,&mut ids);
    let obs=take();ids.sort_unstable();
    write!(docs,"{key}\t{label}\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",text.len(),text.chars().count(),changed as u8,width as u8,edits as u8,text.is_ascii() as u8,ids.len()).unwrap();
    for val in obs {write!(docs,"\t{val}").unwrap();}
    writeln!(docs).unwrap();
    if label=="old" {reference=ids} else {assert_eq!(reference,ids,"{key} {i}");}
   }
   rows+=1;
  }
  cases+=1;
 }
 assert_eq!(cases,64);
 println!("Matched {rows} document ID sets on {cases} fixtures");
}
