#![allow(dead_code,unused_imports,unused_variables,unused_mut)]
use matcher_rs::{Transform as T,RuleKind,Matcher};
#[path="../benches/corpus/fixtures.rs"] mod corpus;
#[path="../benches/corpus/proof.rs"] mod proof;
#[path="../benches/matrix/fixtures.rs"] mod matrix;
#[path="../benches/panel/fixtures.rs"] mod panel;
#[path="../benches/common/dictionary.rs"] mod dictionary;
use dictionary::Dictionary;
#[derive(Clone,Copy,PartialEq,Eq)]
enum Tier {Quick,Standard,Full}
struct Runner<'a>(&'a str);
impl Runner<'_>{
 fn selected(&self, _: &str, _: &str)->bool {true}
 fn coverage(&self)->Tier { Tier::Full }
}
fn account(suite:&str,name:&str,kind:RuleKind,rules:&[(T,u32,String)]) {
    print!("{suite}\t{name}\t{}", rules.len());
    // Necessary for the optional plan, including before pipeline simplification.
    if kind == RuleKind::Expression && rules.iter().any(|(t,_,_)| *t==T::NONE)
       && rules.iter().any(|(t,_,_)| *t!=T::NONE)
       && rules.iter().any(|(_,_,s)|s.contains('|') || s.contains(r"\b")) {
        print!("\tcheck");
        let dict = Dictionary{kind,rules};
        let m = dict.build();
        dict.verify(&m);
    } else {print!("\texcluded");}
    println!();
}
fn main() {
    let runner=Runner("");
    for c in matrix::cases(){account("matrix",c.name,RuleKind::Expression,&c.rules);}
    for c in corpus::cases(&corpus::Options::suite(false,true,vec![])){
        account("corpus-dev",c.name,c.kind,&c.rules);
    }
    varied::run(&runner,"varied");
    decisions::run(&runner);
    mixed::run(&runner);
    shapes::run(&runner);
    let _b=batch::Fixtures::new();
    for n in ["route","route-t7","route-t15","alarm","both"] {
        account("panel",n,RuleKind::Expression,&panel::rules(n));
    }
    for n in [3,4,7,8,32,512] {
        for guards in [false,true] {
            let mut rules = vec![(T::NORMALIZE,0,String::from(r"\bfoo\b"))];
            for i in 1..=n {
                let term=if guards {format!(r"\bword{i}\b&z")} else {format!("word{i}&z")};
                rules.push((T::NONE,i,term));
            }
            account("diagnostic",&format!("g{guards}-{n}"),RuleKind::Expression,&rules);
        }
    }
}
