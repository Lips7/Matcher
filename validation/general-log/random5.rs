#[test]
fn differential_scope_randomized() {
    let mut state = 0x331882babeu64;
    let mut pick = |n: usize| {
        state = state.wrapping_mul(0x5851F42D4C957F2D).wrapping_add(1);
        (state >> 32) as usize % n
    };
    let terms = ["x","xx","xxx","a","b","ab","aa","aab","aba","s","ss","ff","ffi","i","fi","tm","t","m","秋","星","雨","晨","μ","сл","2","10","!","_","a\u{301}"];
    let symbols = ["x","xx","X","ｘ","a","a","ab","b","ba","Aa","aB","ＡＢ","Ａa","ｂ","＿","!","_"," "," "," "," ","ff","ﬁ","ﬀ","ﬃ","ﬄ","f","FI","ss","SS","ß","ẞ","İ","i","㍿","™","Ⓐ","㊕","⾒","⑴","①","ſ","ſſ","İ","星","秋","雨","晨","сл","СЛ","Μ","μ","³","Ａ","㏘","a\u{301}","\u{300}","\u{200d}","\u{fe0f}","🍀","𠁔"];
    let pipelines = [
       P::NORMALIZE,P::DIGIT,P::CONFUSABLE,P::VARIANT,P::DIACRITIC,P::ROMANIZE_COMPACT,
       P::NORMALIZE|P::DIACRITIC,P::NORMALIZE|P::CONFUSABLE|P::DIACRITIC,
       P::VARIANT|P::NORMALIZE|P::DIGIT,P::ROMANIZE_COMPACT|P::NORMALIZE|P::DIACRITIC,
    ];
    for trial in 0..600 {
        let fold = pipelines[trial%pipelines.len()];
        let mut rules = vec![(P::NONE,r"\bnull\b".to_owned()), (fold,r"\bq\b{2,}".to_owned())];
        for i in 0..(2+pick(54)) {
            let terms = if i%2==0 { &terms[..17] } else {&terms[..]};
            let x = terms[pick(terms.len())];
            let y = terms[pick(terms.len())];
            let z = terms[pick(terms.len())];
            let e = match pick(10) {
                0 => format!("{x}~{y}"),
                1 => format!(r"\b{x}\b&{y}~{z}"),
                2 => format!("{x}|{y}{{2,3}}"),
                3 => format!("{x}|{y}{{2,}}~{z}"),
                4 => format!("{x}{{2,}}&{y}{{0,2}}"),
                5 => format!(r"\b{x}|{y}\b~{z}"),
                6 => format!(r"{x}{{0,2}}&\b{y}\b"),
                7 => format!("{x}{{3,}}"),
                _ => x.to_owned(),
            };
            rules.push((if i%2==0 {P::NONE} else {fold},e));
        }
        let build = |p: Option<P>| {
            let mut b = Matcher::builder();
            for (id,(scope,expr)) in rules.iter().enumerate() {
                if p.is_none_or(|p|p==*scope) {
                    b = b.add_expression(id as u32,*scope,expr);
                }
            }
            b.build().unwrap()
        };
        let m = build(None);
        let raw = build(Some(P::NONE));
        let folded = build(Some(fold));
        assert!(m.compiled.joint_fold().is_some(), "{trial} {rules:?}");
        let mut docs = vec![String::new()];
        for len in [2,5,8,18,29,58,96,133,204,310] {
            let mut doc = String::new();
            for _ in 0..len { doc += symbols[pick(symbols.len())]; }
            docs.push(doc);
        }
        docs.push("aa".repeat(322) + "Ａ");
        docs.push("x".repeat(126)+"ABz"+&" ".repeat(200));
        let docs: Vec<_> = docs.iter().map(String::as_str).collect();
        let existence = m.batch_is_match(&docs);
        let witnesses = m.batch_find_any(&docs);
        let first = m.batch_find(&docs);
        let mut ids = m.batch_match_ids(&docs);
        let mut ranges = m.batch_find_all(&docs);
        for (i, &text) in docs.iter().enumerate() {
            let mut expected = raw.find_all(text);
            expected.extend(folded.find_all(text));
            expected.sort_by_key(|hit| hit.id);
            assert_eq!(checked_positions(&m, text), expected, "{trial}: {rules:?} {text:?}");
            assert_eq!(existence[i], !expected.is_empty());
            assert_eq!(first[i], m.find(text));
            ranges[i].sort_by_key(|hit| hit.id);
            ids[i].sort_unstable();
            assert_eq!(ranges[i], expected);
            assert!(ids[i].iter().copied().eq(expected.iter().map(|hit| hit.id)));
            assert_eq!(witnesses[i].is_some(), existence[i]);
            assert!(witnesses[i].is_none_or(|id| ids[i].contains(&id)));
        }
    }
}
