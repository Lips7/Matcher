#[test]
fn family_probe() {
    use crate::{Matcher, Transform, compiler::WindowGoal};
    use std::{fs::read_to_string as read, path::Path,ops::ControlFlow};
    for dir in ["flow/data","flow/confirm-log/work/data","horizon/row-recheck/data"] {
        let dir=Path::new("/workspace/scratch").join(dir).join("external");
        for line in read(dir.join("index.tsv")).unwrap().lines() {
            let mut col=line.split('\t');
            let name=col.next().unwrap();
            if col.next()!=Some("literal") || name.ends_with("-large") {continue;}
            let words=read(dir.join(format!("{name}.rules"))).unwrap();
            let docs=read(dir.join(format!("{name}.docs"))).unwrap();
            let m=words.lines().enumerate().fold(Matcher::builder(),|b,(i,w)|b.add_literal(i as u32,Transform::NONE,w)).build().unwrap();
            let r=m.compiled.plain_rules().unwrap();
            let b=r.batch_dfa().is_some();
            let mut width=0;
            let mut entirely_clear=0;
            let mut candidates=0;
            let mut overrun=0;
            let mut lengths=0;
            let mut first=0;
            let mut lead=0;
            for doc in docs.lines(){
                lengths+=doc.len();
                if let Some(w)=r.windows(doc, WindowGoal::Any)
                    && let Some(p)=&w.pairs {
                    width=p.backend.rows();
                    let _=p.backend.scan(&p.tables,doc.as_bytes(),|pos,_|{
                        candidates+=1;
                        if pos<8 {first+=1;}
                        if pos<24 {lead+=1;}
                        ControlFlow::<()>::Continue(())
                    });
                    entirely_clear+=usize::from(w.clear_vector_blocks(doc.as_bytes()));
                    overrun+=usize::from(w.scan(r.patterns(),doc,|_|usize::MAX).is_err());
                }
            }
            let rows:Vec<_>=docs.lines().collect();
            let count=|size| rows.chunks(size).filter(|chunk| chunk.len()>=8 && b && r.prefer_rows(chunk)).map(|chunk|chunk.len()).sum::<usize>();
            println!("covered\t{name}\t{}\t{}\t{}\t{}",rows.len(),count(8),count(32),count(64));
            println!("diag\t{name}\t{}\t{}\t{}\t{}\t{width}\t{entirely_clear}\t{candidates}\t{overrun}\t{first}\t{lead}", words.lines().count(), docs.lines().count(), lengths, b);
        }
    }
}
