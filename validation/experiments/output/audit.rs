use matcher_rs::{Matcher,Transform};
fn main() {
    let mut cases=0;
    let mut accepted=0;
    let mut hits=0;
    let long=format!("{}-ＡＢＣ ab aa", "x".repeat(4096));
    let docs=["", " ", "aa", "aaa", "aaaa", "a aa", "abc def", "ＡＡＡ", "a-b", "a---ab", "aaa aa veto", "veto aa", "😀aaa","猫犬猫", "猫-犬", "西安", "xian", "xi an", "12", "壹二", "Aß", "aSS", "ab&def", "™", "ff", "ﬀ", "🔥", "fire", "臺灣台湾", "中文", "a ab", "foo bar", "foo", "ＦOO", "fo-o", "café", "é", "e", "cafe", "а", "ab,ab,ab", "abcabcabc", "Xß", "xxxx A-AA", &long];
    for flags in 0..512 {
        let Ok(transform)=Transform::checked(flags) else {continue;};
        for rule in ["a","aa","aa|aaa","aa{2,}","aa{2}","aa~veto","aa{2,}~veto",r"\baa\b","ab","a-b","a|b","ab&def","abc{2,3}&ab","foo|bar~aa", "ss","ff","™","猫","猫犬","xi","西","西安","12","fire","🔥","台湾","e","cafe","f|ff|ﬀ","ab|a-b","a&aa{0,2}"] {
            let Ok(m)=Matcher::builder().add_expression(u32::MAX, transform, rule).build() else {continue};
            accepted+=1;
            let ids=m.batch_match_ids(&docs);
            let found=m.batch_find_all(&docs);
            assert_eq!(ids.len(), docs.len());
            assert_eq!(found.len(), docs.len());
            for (i,doc) in docs.iter().enumerate() {
                let reference=m.match_ids(doc);
                let ranges=m.find_all(doc);
                assert_eq!(ids[i],reference,"flags={flags}, rule={rule}, doc={doc:?}");
                assert_eq!(found[i],ranges,"flags={flags}, rule={rule}, doc={doc:?}");
                assert_eq!(reference.len(),ranges.len(),"flags={flags}, rule={rule}, doc={doc:?}");
                assert_eq!(reference.as_slice(),m.find_any(doc).as_slice(),"flags={flags}, rule={rule}, doc={doc:?}");
                assert_eq!(ranges.as_slice(),m.find(doc).as_slice(),"flags={flags}, rule={rule}, doc={doc:?}");
                cases+=1;
                hits+=ids[i].len();
            }
        }
    }
    println!("checked {accepted} dictionaries, {cases} rows incl {hits} hits");
}
