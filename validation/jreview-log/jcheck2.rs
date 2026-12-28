use matcher_rs::{Matcher,Transform as P};
use std::{hint::black_box,time::Instant};
fn gate(disable: bool) {
    // Single threaded executable for review.
    unsafe { if disable { std::env::set_var("JOINT_DISABLE","1"); } else { std::env::remove_var("JOINT_DISABLE"); }}
}
fn compare(raw: &[String], transform: P, transformed: &[String], texts:&[String], timed:bool) {
    let create = |disable| {
        gate(disable);
        let mut b = Matcher::builder();
        for (i,s) in raw.iter().enumerate() { b=b.add_expression(2*i as u32, P::NONE, s); }
        for (i,s) in transformed.iter().enumerate() { b=b.add_expression(2*i as u32+1, transform, s); }
        b.build().unwrap()
    };
    let m=create(false);
    let old=create(true);
    let texts=texts.iter().map(String::as_str).collect::<Vec<_>>();
    if timed {
        for t in texts {
            print!("n={} token={:?}  ", raw.len(), t.chars().next());
            for (what,f) in [
                ("ids", (|m: &Matcher,t:&str| m.match_ids(t).len()) as fn(&Matcher,&str)->usize),
                ("all", |m: &Matcher,t:&str| m.find_all(t).len()),
                ("any", |m: &Matcher,t:&str| m.find_any(t).is_some() as usize),
                ("first", |m: &Matcher,t:&str| m.find(t).is_some() as usize),
            ] {
                let sample = |x:&Matcher| {
                    let mut min=u128::MAX;
                    for _ in 0..3 {
                        let start=Instant::now(); let n=f(black_box(x),black_box(t)); black_box(n);
                        min=min.min(start.elapsed().as_nanos());
                    }
                    min
                };
                let o=sample(&old);let n=sample(&m);
                print!("{what} {o}->{n} ns ({:.2}x)  ",n as f64/o as f64);
            }
            println!();
        }
        return;
    }
    let mut ids=m.batch_match_ids(&texts);
    let mut ranges=m.batch_find_all(&texts);
    let first=m.batch_find(&texts);
    let any=m.batch_find_any(&texts);
    let found=m.batch_is_match(&texts);
    for (i,&t) in texts.iter().enumerate() {
        let mut exp=old.find_all(t); exp.sort_by_key(|h|h.id);
        let ee: Vec<_>=exp.iter().map(|h|h.id).collect();
        ids[i].sort();ranges[i].sort_by_key(|h|h.id);
        let mut single=m.find_all(t);single.sort_by_key(|h|h.id);
        let mut ones=m.match_ids(t);ones.sort();
        let best=exp.iter().copied().min_by_key(|h|(h.start,h.end,h.id));
        assert_eq!(ranges[i],exp,"{t:?} {raw:?} {transform:?} {transformed:?}");
        assert_eq!(single,exp);
        assert_eq!(ids[i],ee);
        assert_eq!(ones,ee);
        assert_eq!(first[i],best);
        assert_eq!(m.find(t),best);
        assert_eq!(found[i],!ee.is_empty());
        assert_eq!(m.is_match(t),!ee.is_empty());
        for a in [any[i],m.find_any(t)] {
            assert!(a.map_or(ee.is_empty(),|id|ee.contains(&id)),"{a:?} {ee:?} {t:?} {raw:?} {transform:?} {transformed:?}");
        }
    }
}

fn main() {
    for variant in 0..6 {
        println!("Variant {variant}");
        for n in [16,512] {
            let mut raw=(0..n).map(|i|match variant%3{
                0=>format!("a|word{i}~v"),
                1=>format!("a&word{i}"),
                _=>format!("a|word{i}"),
            }).collect::<Vec<_>>();
            raw.push(r"\bsecond\b".to_owned());
            let mut terms=vec![r"\btest\b".to_owned()];
            if variant>=3 {std::mem::swap(&mut raw,&mut terms);}
            let docs=["a","Ａ"].map(|t|t.repeat(4096));
            compare(&raw,P::NORMALIZE,&terms,&docs,true);
        }
    }
}
