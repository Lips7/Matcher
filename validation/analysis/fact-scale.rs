
#[test]
fn audit_joined_fact_masks_on_scale() {
    use std::{fs,path::Path};
    let base=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../third/scale/data/external");
    let mut checked = 0;
    for line in fs::read_to_string(base.join("index.tsv")).unwrap().lines() {
        let key=line.split_whitespace().next().unwrap();
        let words=fs::read_to_string(base.join(format!("{key}.rules"))).unwrap();
        let data=fs::read_to_string(base.join(format!("{key}.docs"))).unwrap();
        let mut c=Compiled::build(words.lines().enumerate().map(|(i,w)| rule(i as u32,if i % 2 == 0 {Transform::NONE} else {Transform::NORMALIZE},w)).collect()).unwrap();
        let active = c.facts.masks.is_some();
        assert_eq!(active, words.lines().count() <= 64);
        if !active {continue;}
        for (id,text) in data.lines().enumerate(){
            let mut ids = vec![];
            c.append_match_ids(text, &mut ids);
            ids.sort_unstable();
            let masks = c.facts.masks.take().unwrap();
            let mut expected = vec![];
            c.append_match_ids(text, &mut expected);
            expected.sort_unstable();
            assert_eq!(ids,expected,"{key} {id}");
            c.facts.masks = Some(masks);
            checked+=1;
        }
    }
    assert_eq!(checked,776);
    println!("Compared {checked} documents using fact masks and nominations");
}
