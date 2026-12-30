use std::collections::BTreeMap;
thread_local! {
    static COUNTS: std::cell::RefCell<BTreeMap<&'static str,usize>> = const { std::cell::RefCell::new(BTreeMap::new()) };
    static ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}
fn record(key:&'static str,value:usize) {
    if ACTIVE.get(){ COUNTS.with_borrow_mut(|c| *c.entry(key).or_default()+=value); }
}
fn flush() -> BTreeMap<&'static str,usize> {
    COUNTS.take()
}
fn main() {
    use std::collections::HashMap;
    use std::fs;
    let mut args=std::env::args().skip(1);
    let mapping=fs::read_to_string(args.next().unwrap()).unwrap();
    let map:HashMap<char,&str>=mapping.lines().filter_map(|row|row.split_once('\t')).map(|(k,v)|(k.chars().next().unwrap(),v)).collect();
    let normalized=|s:&str|{
        let mut t=String::new();
        let mut offsets=Vec::new();
        for (i,c) in s.char_indices() {
            if let Some(v)=map.get(&c){t.push_str(v)}else{t.push(c)};
            offsets.resize(t.len(),(i,i+c.len_utf8()));
        }
        (t,offsets)
    };
    let columns="eligible hit miss raw_winner at_zero at_end source skipped scalars steps outputs raw_checks rejected reverse reverse_bytes groups raw_views raw_view_bytes norm_views norm_view_bytes owned owned_bytes mapped mapped_bytes prefix_calls stream_calls shift_calls single_literal";
    println!("name\tmode\tclass\trows\tbytes\tstart\t{}",columns.replace(' ',"\t"));
    for folder in args {
        let read=|name:&str| fs::read_to_string(std::path::Path::new(&folder).join(name)).unwrap();
        for line in read("index.tsv").lines() {
            let mut fields=line.split('\t');
            let (name,mode)=(fields.next().unwrap(),fields.next().unwrap());
            if mode!="mixed"&&mode!="normalize" {continue}
            let inputs=read(&format!("{name}.docs"));
            let rules=read(&format!("{name}.rules"));
            let mut builder=Matcher::builder();
            let mut terms=Vec::new();
            for (i,word) in rules.lines().enumerate(){
                let norm=mode=="normalize"||i%2==1;
                let t=if norm{Transform::NORMALIZE}else{Transform::NONE};
                let id=i as u32;
                builder=if mode=="mixed"{builder.add_expression(id,t,word)}else{builder.add_literal(id,t,word)};
                terms.push((id,norm,if norm{normalized(word).0}else{word.to_owned()}));
            }
            let m=builder.build().unwrap();
            let mut groups:BTreeMap<&str,BTreeMap<&str,usize>>=BTreeMap::new();
            for text in inputs.lines() {
                let (view,offset)=normalized(text);
                let expected=terms.iter().filter_map(|(id,norm,k)|{
                    let start=if *norm{view.as_str()}else{text}.find(k)?;
                    Some(if *norm{(offset[start].0,offset[start+k.len()-1].1,*id)}else{(start,start+k.len(),*id)})
                }).min();
                let triple=|x:Match|(x.start,x.end,x.id);
                ACTIVE.set(false);
                let actual=m.find(text).map(triple);
                assert_eq!(actual,expected,"{name} {text}");
                ACTIVE.set(true);
                let short=m.find(text).map(triple);
                assert_eq!(short,expected,"{name} {text}");
                let mut candidate=flush();
                assert_eq!(m.compiled.first_before(text).map(triple),expected,"old {name} {text}");
                let mut baseline=flush();
                let class=if candidate.contains_key("eligible"){"stream"}else{"fallback"};
                candidate.remove("groups");
                if class=="fallback"{candidate.clear()}
                baseline.append(&mut candidate);
                let get=|k| baseline.get(k).copied().unwrap_or_default();
                let reached=get("source")+get("skipped");
                baseline.insert("at_end",usize::from(reached==text.len()));
                baseline.insert("rows",1);
                baseline.insert("bytes",text.len());
                if let Some((lo,hi,id))=expected{
                    assert!(class=="fallback"||reached>=hi);
                    baseline.insert("hit",1);
                    baseline.insert("at_zero",usize::from(lo==0));
                    baseline.insert("start",lo);
                    baseline.insert("raw_winner",usize::from(mode=="mixed" && id%2==0));
                }else{
                    assert!(class=="fallback"||reached==text.len());
                    baseline.insert("miss",1);
                }
                let accum=groups.entry(class).or_default();
                for (k,n) in baseline{*accum.entry(k).or_default()+=n}
            }
            for (class,count) in groups{
                print!("{name}\t{mode}\t{class}");
                for key in "rows bytes start".split_whitespace().chain(columns.split_whitespace()){
                    print!("\t{}",count.get(key).copied().unwrap_or_default());
                }
                println!();
            }
        }
    }
}
