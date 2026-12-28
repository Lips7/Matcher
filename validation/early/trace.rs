#[test]
fn trace_early(){
 eprintln!("NONEMPTY {}",crate::views::NORMALIZE_NONEMPTY);
 for folder in ["/workspace/scratch/flow/data/external","/workspace/scratch/flow/confirm-log/work/data/external","/workspace/scratch/horizon/scope-log/ordinary/external"]{
   let p=std::path::Path::new(folder);
   for ix in std::fs::read_to_string(p.join("index.tsv")).unwrap().lines(){
    let mut fields=ix.split('\t');
    let name=fields.next().unwrap();
    if fields.next()!=Some("mixed"){continue;}
    let mut b=Matcher::builder();
    let rules = std::fs::read_to_string(p.join(format!("{name}.rules"))).unwrap();
    for (i,r) in rules.lines().enumerate(){
       b=b.add_expression(i as u32,if i%2==0{P::NONE}else{P::NORMALIZE},r);
    }
    let m=b.build().unwrap();
    for (i,t) in std::fs::read_to_string(p.join(format!("{name}.docs"))).unwrap().lines().enumerate(){
      eprintln!("BEGIN {} {} {}",name,i,t.len());
      let matched=m.is_match(t);
      eprintln!("END {matched}");
    }
   }
 }
}
