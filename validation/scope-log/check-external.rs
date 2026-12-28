#[test]
fn external_mixed_scope_oracle() {
    let mut disagreements=0;
    let mut checked=0;
    let mut selected=0;
    for folder in ["/workspace/scratch/flow/data/external","/workspace/scratch/flow/confirm-log/work/data/external"] {
        let root=std::path::Path::new(folder);
        for line in std::fs::read_to_string(root.join("index.tsv")).unwrap().lines(){
            let mut fields=line.split('\t');
            let name=fields.next().unwrap();
            if fields.next()!=Some("mixed"){continue;}
            let rules=std::fs::read_to_string(root.join(format!("{name}.rules"))).unwrap();
            let docs=std::fs::read_to_string(root.join(format!("{name}.docs"))).unwrap();
            let build=|mode:usize|{
                let mut builder=Matcher::builder();
                for (i,rule) in rules.lines().enumerate(){
                    if mode==2||mode==i%2{
                        builder=builder.add_expression(i as u32,if i%2==0 {P::NONE}else{P::NORMALIZE},rule);
                    }
                }
                builder.build().unwrap()
            };
            let raw=build(0); let norm=build(1); let both=build(2);
            if both.compiled.joint_fold().is_some(){selected+=1;}
            for (i,doc) in docs.lines().enumerate(){
                checked+=1;
                let mut expected=raw.find_all(doc);expected.extend(norm.find_all(doc));
                expected.sort_by_key(|h|h.id);
                let actual=checked_positions(&both,doc);
                if actual!=expected{
                    disagreements+=1;
                    if disagreements<8{
                        for h in expected.iter().filter(|h|!actual.contains(h)) {eprintln!("MISSING {name} {i} {h:?} {} {}",rules.lines().nth(h.id as usize).unwrap(), &doc[h.start..h.end]);}
                        for h in actual.iter().filter(|h|!expected.contains(h)) {eprintln!("ADDED {name} {i} {h:?} {} {}",rules.lines().nth(h.id as usize).unwrap(), &doc[h.start..h.end]);}
                    }
                }
            }
        }
    }
    eprintln!("{selected} joint fixtures, {checked} checked docs and {disagreements} disagreements with separate raw and transformed matchers");
    assert_eq!(disagreements,0);
}
