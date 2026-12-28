use matcher_rs::{Matcher,Transform as T};
use std::{hint::black_box,time::Instant};
fn run(m:&Matcher, docs:&[&str], mode:&str) -> Vec<Vec<u32>> {
    match mode {
        "contract_full" => m.batch_match_ids(docs),
        "contract_any" => docs.iter().map(|s| m.find_any(s).map_or_else(Vec::new, |id| vec![id])).collect(),
        "contract_bool" => docs.iter().map(|s| if m.is_match(s) {vec![77]}else{Vec::new()}).collect(),
        _=>unreachable!()
    }
}
fn main() {
 let args=std::env::args().collect::<Vec<_>>();
 let mode=std::path::Path::new(&args[0]).file_name().unwrap().to_str().unwrap();
 let (pat,mask)=match args[1].as_str() {
  "literal"=>("aa",T::NONE),
  "fold"=>("aa",T::NORMALIZE),
  "compact"=>("aa",T::DELETE|T::NORMALIZE),
  "threshold"=>("aa{2,}",T::NONE),
  "exact"=>("aa{2}",T::NONE),
  "guards"=>(r"\baa\b",T::NONE),
  "veto"=>("aa~veto",T::NONE),
  "either"=>("aa|a-b|b",T::NONE),
  "joined"=>("aa&b~veto",T::DELETE|T::NORMALIZE),
  "unicode"=>("猫",T::ROMANIZE),
  _=>unreachable!()};
 let m=Matcher::builder().add_expression(77,mask,pat).build().unwrap();
 let pad="x".repeat(if args[2]=="short" {0}else{4096});
 let values:Vec<_>=(0..64).map(|i| {
   let value=["","aa","aaa","aaaa"," AA aa ", "Ａ-ＡＢ", "猫", "abcaa ab veto","b","a-a","veto", "aaa b", " aaxaa ", "bbaa","aa-aaaa","xx aa,aa "][i%16];
   if i%2==0 {format!("{value}{i:02}{pad}")}else{format!("{pad}{i:02} {value}")}
 }).collect();
 let docs:Vec<_>=values.iter().map(|x|x.as_str()).collect();
 let reference=m.batch_match_ids(&docs);
 let proof=reference.iter().fold(0u64,|a,b|(a<<1) + b.len() as u64);
 assert_eq!(run(&m,&docs,mode),reference);
 println!("ready");
 for line in std::io::stdin().lines() {
     let n=line.unwrap().parse::<usize>().unwrap();
     if n==0 {break;}
     let start=Instant::now();
     for _ in 0..n {black_box(run(black_box(&m),black_box(&docs),mode));}
     println!("{}",start.elapsed().as_nanos());
 }
 println!("{} {proof:016x}",docs.len());
}
