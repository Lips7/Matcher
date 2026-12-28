#[test]
fn critical_joint_scopes(){
  let mut seed=8063u32;
  let mut next=|m:usize|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize%m};
  let mut n=0;
  for (pipeline,key,generated) in [
    (P::DIACRITIC, "cafe", "cafe\u{301}"),
    (P::CONFUSABLE, "cat", "cаt"),
    (P::DIGIT, "12", "⑴②"),
    (P::VARIANT, "国", "國"),
    (P::NORMALIZE, "ss", "ß"),
    (P::NORMALIZE | P::DIACRITIC, "cafe", "ＣＡＦÉ"),
    (P::NORMALIZE | P::VARIANT | P::DIGIT, "见1", "⾒⑴"),
    (P::ROMANIZE_COMPACT, "xian", "西安"),
  ]{
    let build=|scopes:&[P]|{
      let mut b=Matcher::builder();
      for &scope in scopes{
        for k in 0..15{
          let expr=match k%3 {
            0=>format!(r"\b{key}\b&x{k}"),
            1=>format!("{key}{{2,}}~stop{k}"),
            _=>format!(r"\b{key}\b|ok~stop{k}"),
          };
          b=b.add_expression(k*2+u32::from(scope==pipeline),scope,expr);
        }
      }
      b.build().unwrap()
    };
    let both=build(&[P::NONE,pipeline]);
    if both.compiled.joint_fold().is_none() {eprintln!("no joint: {pipeline:?}"); continue;}
    let raw=build(&[P::NONE]);let folded=build(&[pipeline]);
    for _ in 0..160{
      let mut s=" ".repeat([0,121,124,126,127,128,254,510][next(8)]);
      let words=[key,generated,"ok","stop5","x0","x12","x9","\u{301}","\0","⚡"," ",",","x","Ａ", "x9 "," ","ё","1"];
      for _ in 0..next(35)+1{s.push_str(words[next(words.len())]);}
      if next(2)==1{s.push_str(&" ".repeat(280));}
      let mut expected=raw.find_all(&s);expected.extend(folded.find_all(&s));expected.sort_by_key(|m|m.id);
      let got=checked_positions(&both,&s);
      assert_eq!(got,expected,"{pipeline:?} {s:?}");
      n+=1;
    }
  }
  eprintln!("{n} scope checks");
}
