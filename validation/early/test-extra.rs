
#[test]
fn generated_window_boundaries(){
  let mut total=0;
  for pipeline in [P::NORMALIZE,P::NORMALIZE|P::VARIANT] {
    for width in [1,4,12,64,65,85] {
      let long="a".repeat(width);
      let counted=format!(r"\b{long}\b{{2,}}&end");
      let m=Matcher::builder()
        .add_expression(0,P::NONE,r"\bkey\b{2,}&done")
        .add_expression(1,pipeline,&counted)
        .add_expression(2,pipeline,r"\bdass\b&target")
        .add_expression(3,pipeline,r"ss{2,}&keep~stop")
        .add_expression(4,pipeline,r"ß&test~stop")
        .build().unwrap();
      assert!(m.compiled.joint_fold().is_some());
      let mut state=1420531_u64;
      let mut roll=|n:usize| {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state>>32)as usize)%n
      };
      let wide="Ａ".repeat(width);
      let upper="A".repeat(width);
      let tokens=["key","KEY","key_","_key","💡key","done","end","sS","ß","daß","DAL","target","keep","ＳＴＯＰ","test","ＤＡＳＳ","sS","é","ßß","終","ß","漢","ﬃ","Ｓ","_","💡",&wide,&upper,&long];
      for _ in 0..1152 {
        let mut doc=String::new();
        let size=[127usize,128,129,255,256,349,375,380,515,738,859,1024,1421,1700,2022,3711][roll(16)].saturating_sub(roll(32));
        for _ in 0..1+roll(8) {doc.push_str(tokens[roll(tokens.len())]);doc.push(' ');}
        if doc.len()<size {doc.push_str(&" ".repeat(size-doc.len()));}
        for _ in 0..1+roll(7) {doc.push_str(tokens[roll(tokens.len())]);doc.push(' ');}
        doc.push_str(&" ".repeat(roll(1800)));
        for _ in 0..1+roll(10) {doc.push_str(tokens[roll(tokens.len())]);doc.push(' ');}
        let _=checked_positions(&m,&doc);
        total+=1;
      }
    }
  }
  eprintln!("{total} random documents including overlapping windows, width limits and fallback");
}
