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
fn perf_one() {
    for n in [1,16,128,512] {
        let raw=(0..n).map(|i|format!("a|word{i}")).collect::<Vec<_>>();
        let terms=vec![r"\btest\b".to_owned()];
        let docs=["a","Ａ","X","b"].map(|t|t.repeat(4096));
        compare(&raw,P::NORMALIZE,&terms,&docs,true);
    }
}
fn perf_two() {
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
fn differential() {
   let mut seed=1812433253u64;
   let mut next=|n:usize| {seed ^= seed<<13; seed ^= seed>>7; seed ^= seed<<17; (seed as usize)%n};
   let flags=[P::DIGIT,P::NORMALIZE,P::VARIANT,P::CONFUSABLE,P::ROMANIZE_COMPACT,P::DIACRITIC];
   for mask in 1..64 {
      let mut p=P::NONE;
      for (i,flag) in flags.iter().enumerate(){ if mask&(1<<i)!=0 {p|=*flag;} }
      for pass in 0..10 {
         let mut raw=vec![r"\bx\b".to_owned()];
         let mut fold=vec![r"\by\b".to_owned()];
         let stable=["a","b","1","2","3","s","ss","ab","aba","xian","guo","f","ffi","é ","!",".","💛"," ","\0","i","l","t","m","tm","xi","an","cafe","e","cat","_","9","4","w","0"];
         let unstable=["Ａ","Ｂ","⑴","①","參","ß","ẞ","ａb","ＡＢa","西安","國","ſ","ﬃ","É\u{301}","！","．","💛","　","\0","İ","ｌ","Ⓣ","ｍ","™","西","安","ＣＡＦÉ","é","cаt","＿","九","四","Ｗ","零"];
         let ids=1+next(24);
         for _ in 0..ids {
            let term=next(stable.len());
            let first=stable[if term==13 {16}else{term}];
            let second=stable[next(12)];
            let right=if next(2)==0 {""} else {"\\b"};
            let left=if next(2)==0 {""} else {"\\b"};
            let suffix=["{2,}","{2,3}","{1}","{1,2}","",""][next(6)];
            let extra=["~q","","&2","&b|3~v","","~z|q","~word"][next(7)];
            let or=if next(2)==0 {format!("|{second}")} else {String::new()};
            raw.push(format!("{left}{first}{right}{or}{suffix}{extra}"));
            let transformed=if next(2)==0 {first} else {unstable[term]};
            fold.push(format!("{left}{transformed}{right}{or}{suffix}{extra}"));
         }
         if pass%4==0 {fold.push(format!("{}|c", "x".repeat(130+pass))); }
         let mut docs=vec![String::new(),"\u{301}".repeat(500),"x".repeat(512),"𠂒".repeat(33),"ＡaＡa".repeat(110)];
         let chars=["a","aa","Ａ","ss","ß","x","y","i","Ａb","xx","ﬀ","v"," ","!","\0","1","e","\u{301}","\u{302}","西","安","㍿","明","™","Ｘ","💛","🇺🇸","郭","q","\r\n"];
         for _ in 0..20 {
            let mut s=" ".repeat([0,1,0,0,124,126,127,128,380,4095][next(10)]);
            let count=next(50)+1;
            for _ in 0..count {
               s.push_str(match next(4){
                0=>unstable[next(unstable.len())],
                1=>stable[next(stable.len())],
                _=>chars[next(chars.len())]
               });
            }
            if next(2)==0 { s.push_str(&" ".repeat(256)); }
            docs.push(s);
         }
         compare(&raw,p,&fold,&docs,false);
      }
   }
   println!("ok 630 dictionary pairs, 15,750 document pairs");
}
fn anchors() {
    let docs=["word001".repeat(1024)+"z", "word001".repeat(1024),"WORD001".repeat(1024)+"z","Ａ".repeat(4096)];
    for n in [4,16,512] {
        let mut raw=(0..n).map(|i|format!("word{i:03}&z")).collect::<Vec<_>>();
        let mut terms=vec![r"\btest\b".to_owned()];
        compare(&raw,P::NORMALIZE,&terms,&docs,true);
        std::mem::swap(&mut raw,&mut terms);
        compare(&raw,P::NORMALIZE,&terms,&docs,true);
    }
}

fn variant_simplification() {
   let docs=["word001音".repeat(1024)+"z","word001音".repeat(1024)];
   let raw=vec![r"\btest\b".to_owned()];
   let mut terms=vec!["foo|bar~v".to_owned()];
   terms.extend((0..4).map(|i| format!("word{i:03}音&z")));
   println!("Variant simplification case");
   compare(&raw,P::VARIANT,&terms,&docs,true);
   compare(&raw,P::VARIANT,&terms,&docs,false);
   let terms=vec!["foo~bar".to_owned(),"word001音".to_owned()];
   println!("Direct simplification case");
   compare(&raw,P::VARIANT,&terms,&docs,true);
   compare(&raw,P::VARIANT,&terms,&docs,false);
}
fn main() {
   perf_one(); perf_two(); differential();
   println!("Anchors");
   anchors();
   variant_simplification();
}
