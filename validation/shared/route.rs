
#[test]
fn challenge_plans() {
    use std::path::PathBuf;
    let root=PathBuf::from(std::env::var_os("MATCHER_BENCH_DATA").unwrap()).join("external");
    println!("PLAN\tcase\tbatch\tmasks\tlimits\tmax_targets\tpresence\tavg_hits\tmax_hits\tavg_subscribers\tmax_subscribers\trows_repeated\trepeated_with_route");
    for line in std::fs::read_to_string(root.join("index.tsv")).unwrap().lines(){
        let cols:Vec<_>=line.split('\t').collect();
        let rules=std::fs::read_to_string(root.join(format!("{}.rules",cols[0]))).unwrap();
        let docs=std::fs::read_to_string(root.join(format!("{}.docs",cols[0]))).unwrap();
        let mut b=Matcher::builder();
        for (i,r) in rules.lines().enumerate(){
            b=b.add_expression(i as u32, if cols[1]=="mixed"&&i%2!=0{Transform::NORMALIZE}else{Transform::NONE},r);
        }
        let m=b.build().unwrap();
        for (i,r) in rules.lines().enumerate(){assert!(m.rule(i as u32).is_some(),"missing {} {i} {r}",cols[0]);}
        let docs:Vec<_>=docs.lines().collect();
        let rows=docs.len();
        let candidate=m.compiled.proof_rows(&docs);
        let group=candidate.as_ref().map(|(g,_)|*g).or_else(||m.compiled.joint_fold()).or_else(||m.compiled.remapped()).unwrap_or(&m.compiled.groups[0]);
        let mut sum=0;
        let mut max=0;
        let mut ops=0;
        let mut highest=0;
        let mut repeated=0;
        let mut routed=0;
        for text in &docs{
            let mut counts=vec![0;group.targets.len()];
            let mut total=0;
            let _:std::ops::ControlFlow<()>=group.index.occurrences(text,|pat,_|{
                if let Some(bucket)=counts.get_mut(pat){*bucket+=1;total+=group.targets[pat].len();}
                std::ops::ControlFlow::Continue(())
            });
            let hits=counts.iter().sum::<usize>();
            sum+=hits;max=max.max(hits);ops+=total;highest=highest.max(total);
            repeated+=usize::from(counts.iter().any(|&n|n>1));
            routed+=usize::from(counts.iter().enumerate().any(|(i,&n)|n>1&&group.route_slots.get(i).is_some_and(|x|x.is_some())));
        }
        println!("PLAN\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{:.2}\t{}\t{}\t{}",cols[0],candidate.is_some(),group.local_masks().is_some(),group.limits.len(),group.targets.iter().map(|t|t.len()).max().unwrap_or(0),group.presence_only,sum as f64/rows as f64,max,ops as f64/rows as f64,highest,repeated,routed);
        let mut ids=m.batch_match_ids(&docs);
        let mut all=m.batch_find_all(&docs);
        let first=m.batch_find(&docs);
        for (i,&doc) in docs.iter().enumerate(){
            let mut expected=m.find_all(doc);
            expected.sort_by_key(|h|h.id);
            all[i].sort_by_key(|h|h.id);ids[i].sort_unstable();
            assert_eq!(expected,all[i]);
            assert!(ids[i].iter().copied().eq(expected.iter().map(|h|h.id)));
            assert_eq!(first[i],m.find(doc));
        }
    }
}
