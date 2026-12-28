from pathlib import Path
import sys
p=Path("matcher_rs/tests/unit/search/batch.rs")
v=int(sys.argv[1])
if v in (1,2,3,4):
 t=p.read_text().replace('skip_ascii: false,','skip_ascii: false,\n        '+('filter' if v in (3,4) else 'rules')+': None,')
 if v in (3,4): t=t.replace('prepare_witnesses(&dfa, &mut','prepare_witnesses(&dfa, None, &mut')
else:
 f="|| None" if v in (6,7) else "|_| 0"
 t=p.read_text().replace('(&docs, |_,','(&docs, '+f+', |_,').replace('prepare_witnesses(&dfa, &mut','prepare_witnesses(&dfa, '+f+', &mut')
p.write_text(t)
p=Path('matcher_rs/tests/unit/query/batch.rs')
p.write_text(p.read_text()+'''
#[test]
fn filtered_witness_drain_preserves_crossing_matches_and_short_tails() {
    for n in [8, 24] {
        let mut words: Vec<String> = ["abcd猫", "abcd猫虎", "xλ💕", "xyz", "abcdefghijls", "abcdefghiory"]
            .into_iter().map(str::to_owned).collect();
        words.extend((words.len()..n).map(|i| format!("{}mark{i}", (b'a' + i as u8) as char)));
        let matcher = words.iter().enumerate().fold(Matcher::builder(), |b, (i,w)| b.add_literal(i as u32, Transform::NONE, w.as_str())).build().unwrap();
        let rules = matcher.compiled.plain_rules().unwrap();
        assert!(rules.batch_dfa().is_some());
        for len in [128, 192, 385, 513, 4096] {
            let padding="#".repeat(len);
            for needle in ["abcd猫虎", "xλ💕", "xyz", "abcdefghiory", "abcdefghi#ry"] {
                for at in (0..=100).chain(len-20..=len) {
                    let text=format!("{}{needle}{}", &padding[..at], &padding[at..]);
                    let docs=[&text[..],"!", "", "!", "!", "!", "!", "!"];
                    let expected=matcher.match_ids(&text);
                    let bits=matcher.batch_is_match(&docs);
                    let ids=matcher.batch_find_any(&docs);
                    assert_eq!(bits[0],!expected.is_empty());
                    assert_eq!(ids[0].is_some(),bits[0]);
                    assert!(ids[0].is_none_or(|id| expected.contains(&id)));
                    assert!(!bits[1..].iter().any(|&b| b));
                    assert!(ids[1..].iter().all(Option::is_none));
                }
            }
        }
    }
}
''')
p=Path("matcher_rs/tests/unit/search/batch.rs")
p.write_text(p.read_text().replace('batch.visit(&docs, || None, ','batch.visit(&docs, ').replace('batch.visit(&docs, |_| 0, ','batch.visit(&docs, '))
