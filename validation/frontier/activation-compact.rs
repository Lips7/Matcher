#[test]
#[ignore]
fn count_exposed_starts() {
    use std::fs::read_to_string;
    use std::path::PathBuf;
    let base=PathBuf::from(std::env::var("FRONTIER_DATA").unwrap());
    let packet=PathBuf::from(std::env::var("FRONTIER_PACKAGE").unwrap());
    for (panel,path) in [
        ("novel-s","continuum/unstable/novel"),
        ("novel-hold-s","continuum/unstable/novel"),
        ("natural-cjk","rethink/mine/compounds"),
        ("natural-other","rethink/mine/compounds"),
        ("language-s","continuum/unstable/language"),
        ("fresh-eval","flow/data"),
        ("confirm-eval","flow/confirm-log/work/data"),
        ("hold-eval","horizon/hold/data"),
        ("rules-eval","horizon/scope-log/ordinary"),
        ("core","ongoing/main/extra/data"),
    ] {
        let root=base.join(path).join("external");
        let plan=read_to_string(packet.join("plans").join(format!("{panel}.txt"))).unwrap();
        for cell in plan.lines().filter(|s|s.starts_with("external/")) {
            let case=cell.split('/').nth(1).unwrap();
            let lines=read_to_string(root.join(format!("{case}.rules"))).unwrap();
            let words=lines.lines().enumerate().map(|(i,s)| (if i%2==1 {Transform::NORMALIZE} else {Transform::NONE},s)).collect::<Vec<_>>();
            let compiled=compile(&words);
            let group=compiled.joint_fold().or_else(||compiled.remapped());
            if let Some(starts) = group.and_then(|g|g.starts.as_deref()) {
                let (slots, slot_bytes, words, metadata) = starts.footprint();
                println!("MEM\t{panel}\t{case}\t{slots}\t{slot_bytes}\t{words}\t{metadata}");
            }
            let mut scratch=Scratch::new();
            let texts=read_to_string(root.join(format!("{case}.docs"))).unwrap();
            let mut n=0;let mut active=0;let mut proved=0;let mut matches=0;let mut bytes=0;let mut covered=0;
            for text in texts.lines() {
                n+=1;
                let mut all=Vec::new();
                compiled.append_find_all(text,&mut all);
                let expected=all.into_iter().min_by_key(|m|(m.start,m.end,m.id));
                assert_eq!(compiled.find(text), expected,"{} row {}",case,n);
                matches+=usize::from(expected.is_some());
                bytes+=text.len();
                if text.len()>=crate::search::MIN_BLOCK_BYTES && let Some(g)=group
                    && g.starts.is_some() && !(g.requires_non_ascii && text.is_ascii())
                {
                    active+=1;
                    if let Some(hit)=g.check_starts(text,&mut scratch) {
                        assert_eq!(Some(hit),expected);
                        proved+=1;
                        covered+=text.len();
                    }
                }
            }
            println!("ACT\t{panel}\t{case}\t{n}\t{matches}\t{active}\t{proved}\t{bytes}\t{covered}");
        }
    }
}
