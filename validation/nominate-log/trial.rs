use matcher_rs::{Matcher, Transform as P};
use std::{hint::black_box, time::Instant};
fn main() {
    let mut args = std::env::args().skip(1);
    let which = args.next().unwrap();
    let api = args.next().unwrap();
    let (_,name) = which.split_once('/').unwrap();
    let m = Matcher::builder()
        .add_expression(9, P::NONE, r"\bfoo\b&bar")
        .add_expression(21, P::NORMALIZE, r"\bbaz\b&qux")
        .add_expression(42, P::NORMALIZE, "one&two~stop")
        .build().unwrap();
    let (head, id) = match name {
        "raw1" => ("foo bar", Some(9)),
        "raw2" => ("bar foo", Some(9)),
        "fold1" => ("ＢＡＺ QUX", Some(21)),
        "fold2" => ("QUX ＢＡＺ", Some(21)),
        "veto" => ("one two", None),
        "miss" => ("bar", None),
        "empty" => ("hello", None),
        _ => panic!()
    };
    let filler = if which.starts_with("edited") {" Ｗritten text"} else {" plain example"};
    let text = format!("{head} {} stop", filler.repeat(92));
    let run = || {
        if api == "find_any" {black_box(m.find_any(black_box(&text)));}
        else {black_box(m.is_match(black_box(&text)));}
    };
    assert_eq!(m.find_any(&text), id);
    assert_eq!(m.is_match(&text), id.is_some());
    run();
    println!("ready");
    for line in std::io::stdin().lines() {
        let n:usize = line.unwrap().parse().unwrap();
        if n==0 {break;}
        let start=Instant::now();
        for _ in 0..n {run();}
        println!("{}", start.elapsed().as_nanos());
    }
    println!("1 {}",id.unwrap_or_default());
}
