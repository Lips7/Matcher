use matcher_rs::{Match, Matcher, Transform};
fn main() {
    for rule in ["ffix|i","i|ffix","ffix|f","f|ffix","ffix|fi","fi|ffix"] {
        for raw in [false,true] {
            let mut b=Matcher::builder().add_expression(1,Transform::NORMALIZE,rule);
            if raw { b=b.add_expression(2,Transform::NONE,"Missing"); }
            let m=b.build().unwrap();
            for pad in [0,63,128,380,384,4096] {
                let text=format!("{}ﬃx{}", " ".repeat(pad), " ".repeat(pad));
                let wanted=Match{id:1,start:pad,end:pad+3};
                let first=m.find(&text);let hits=m.find_all(&text);
                assert_eq!(first,Some(wanted),"{rule}/{raw}/{pad}");
                assert_eq!(hits,[wanted],"{rule}/{raw}/{pad}");
            }
        }
    }
    println!("72 source-tie cases verified for both position APIs.");
}
