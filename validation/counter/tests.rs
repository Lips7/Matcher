
#[test]
fn counter_generated_carry() {
    let mut count=0;
    for width in [1,2,8,31,32,61,62,63,64,65] {
        let word="a".repeat(width);
        let expr=format!(r"\b{word}\b{{2,}}&target");
        let m=Matcher::builder()
            .add_expression(1,P::NONE,r"\bkey\b&base")
            .add_expression(2,P::NORMALIZE,&expr)
            .add_expression(3,P::NORMALIZE,r"\bbar\b&cat~stop")
            .add_expression(4,P::NORMALIZE,r"ss{2,3}&dass")
            .build().unwrap();
        assert!(m.compiled.joint_fold().unwrap().ascii_folded);
        for anchor in [128usize,256,350,382,814,1782] {
            for i in 0..9 {
                for (token,left,right,ok) in [
                    ("𝕒"," "," ",true),("Ａ"," ","_",false),("Ａ"," "," ",true),
                    ("a","開"," ",false),("A"," "," ",true),("𝕒","_"," ",false)
                ] {
                    let wide=token.repeat(width);
                    let n=anchor.saturating_sub(i*wide.len()/8);
                    let doc=format!("{}{left}{wide}{right}{} {word} TARGET"," ".repeat(n)," ".repeat(450));
                    let actual=checked_positions(&m,&doc);
                    assert_eq!(actual.len(),usize::from(ok),"{width} {n} {token} {left} {right}");
                    assert_eq!(m.find_any(&doc),ok.then_some(2));
                    count+=1;
                }
            }
        }
    }
    eprintln!("counter carry with known answers {count}");
}

#[test]
fn counter_forced_collision() {
    let mut b=Matcher::builder();
    for i in 0..96 {
        let transform=if i%2==0 {P::NONE}else{P::NORMALIZE};
        b=b.add_expression(i,transform,format!(r"\ba{i:03}\b&\bz{i:03}\b"));
    }
    let both=b.add_expression(96,P::NORMALIZE,r"\bbar\b&cat~stop")
        .add_expression(97,P::NORMALIZE,r"\btoken\b{2,3}&first").build().unwrap();
    assert!(both.compiled.joint_fold().unwrap().ascii_folded);
    let mut docs=Vec::new(); let mut expected=Vec::new();
    for i in 0..96 {
        let all=(0..96).map(|n|format!("a{n:03} ")).collect::<String>();
        let others=(0..96).filter(|&n|n!=i).map(|n|format!("a{n:03} ")).collect::<String>();
        for pad in [0,31,510] {
            let gap=" ".repeat(pad);
            for (doc,proof) in [
                (format!("{all}{gap}z{i:03}"),Some(i)),
                (format!("{others}{gap}z{i:03}"),None),
                (format!("z{i:03} {gap}{all}"),Some(i)),
                (format!("{all}{gap}Z{i:03}"),(i%2==1).then_some(i)),
                (format!("{all}bar cat {gap} STOP"),None),
                (format!("{all}first token token {gap} token token"),None),
                (format!("{all}first token token {gap}"),Some(97)),
                (String::new(),None)
            ] {
                assert_eq!(both.find_any(&doc),proof);
                let hits=checked_positions(&both,&doc);
                assert_eq!(hits.first().map(|h|h.id),proof);
                docs.push(doc);expected.push(proof);
            }
        }
    }
    let refs=docs.iter().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(both.batch_find_any(&refs),expected);
    assert_eq!(both.batch_is_match(&refs),expected.iter().map(Option::is_some).collect::<Vec<_>>());
    eprintln!("counter forced collision with known answers {}",docs.len());
}

#[test]
fn counter_generated_keys() {
    let mut checked=0;
    for line in include_str!("../../../process_map/NORMALIZE.txt").lines() {
        let Some((key,_))=line.split_once('\t') else{continue};
        for cut in [15,16,31,32,62,63,64,65,126,127,128,129] {
            let text=format!("{}{}{}", "X".repeat(cut),key," ".repeat(140));
            assert_eq!(crate::views::only_ascii_case_changes(&text),key.is_ascii());
            checked+=1;
        }
    }
    eprintln!("counter generated keys {checked}");
}

#[test]
fn counter_observed_scopes() {
    let dir=std::path::Path::new("/workspace/scratch/horizon/counter/data/external");
    let mut checked=0;
    let mut folded=0;
    let mut num=0;
    for row in std::fs::read_to_string(dir.join("index.tsv")).unwrap().lines() {
        let c=row.split('\t').next().unwrap();
        let rules=std::fs::read_to_string(dir.join(format!("{c}.rules"))).unwrap();
        let docs=std::fs::read_to_string(dir.join(format!("{c}.docs"))).unwrap();
        let [raw,norm,both]=[0,1,2].map(|filter|{
            rules.lines().enumerate().filter(|(i,_)|filter==2||*i%2==filter)
                .fold(Matcher::builder(),|b,(i,rule)|b.add_expression(i as u32, if i%2==0{P::NONE}else{P::NORMALIZE},rule))
                .build().unwrap()
        });
        let plan=both.compiled.joint_fold().expect(c);
        folded+=usize::from(plan.ascii_folded);num+=1;
        for doc in docs.lines() {
            let mut expected=raw.find_all(doc); expected.extend(norm.find_all(doc));
            expected.sort_unstable_by_key(|h|h.id);
            assert_eq!(checked_positions(&both,doc),expected);
            checked+=1;
        }
    }
    eprintln!("counter observed scopes {num} joint, {folded} folded, {checked} documents");
}
