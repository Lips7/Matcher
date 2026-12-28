#[test]
fn generated_joint_scope_oracle() {
    let build = |mode: usize| {
        let mut b = Matcher::builder();
        for (kind,expr) in [
            r"\bshared\b&dass",
            r"\bshared\b~deny",
            r"\bshared\b{2,}&entry",
            r"first|entry&block",
            r"a&shared~value",
            r"ss{2,}&dass",
            r"ffi|ss&shared",
            r"one&two",
        ].iter().enumerate() {
            for (i,tx) in [P::NONE,P::NORMALIZE].into_iter().enumerate(){
                if mode==2 || mode==i {
                    b=b.add_expression((2*kind+i) as u32,tx,*expr);
                }
            }
        }
        b.build().unwrap()
    };
    let raw=build(0);let norm=build(1);let both=build(2);
    assert!(both.compiled.joint_fold().unwrap().ascii_folded);
    let alphabets = [
        &["SHARED","shared","sHared","entry","DASS","dass","deny","block","ENTRY","first","one","two", "a", "A", "sS","ffi"][..],
        &["SHARED","shared","sHared","entry","DASS","dass","deny","block","ENTRY","first","one","two", "a", "A", "sS","ffi","🌙","漢","ਜ","Ж"][..],
        &["SHARED","shared","ｓｈａｒｅｄ","entry","DASS","dass","deny","block","ENTRY","first","one","two", "a", "A", "sS","ffi","ß","ﬃ","ＤＥＮＹ","Ａ","daß","ßß","ＤＡＳＳ","💡","é","İ"][..],
    ];
    let mut state=1420531_u64;
    let mut roll=|n:usize| {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state>>32)as usize)%n
    };
    let mut checked=0;
    for choices in alphabets {
        for _ in 0..1400 {
            let mut doc=" ".repeat([0,0,0,3,60,115,121,122,123,126,127,128,130,255,4040][roll(15)]);
            for _ in 0..1+roll(12){
                doc.push_str(choices[roll(choices.len())]);
                doc.push_str([" "," "," ","_","",".","  "][roll(7)]);
            }
            if roll(2)==1 { doc.push_str(&" ".repeat(260)); }
            let mut expected=raw.find_all(&doc); expected.extend(norm.find_all(&doc));
            expected.sort_by_key(|x| x.id);
            assert_eq!(checked_positions(&both,&doc),expected,"{doc:?}");
            checked+=1;
        }
    }
    eprintln!("{checked} generated differential documents");
}
