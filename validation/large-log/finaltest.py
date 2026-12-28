from pathlib import Path
p=Path('matcher_rs/tests/unit/search/lanes.rs')
s=p.read_text()
s=s.replace('''    let matcher = refs.iter().enumerate().fold(Matcher::builder(), |builder, (id, word)| {
        builder.add_literal(id as u32, Transform::NONE, *word)
    }).build().unwrap();
''','')
a=s.index('    let check = |text: &str| {')
b=s.index('    for len in minimum..',a)
s=s[:a]+'''    let check = |text: &str| {
        let mut seen = vec![false; refs.len()];
        let mut got = vec![None; refs.len()];
        let _: std::ops::ControlFlow<()> = index.distinct(
            text,
            |id| !std::mem::replace(&mut seen[id], true),
            |id, span| {
                assert!(got[id].replace(span).is_none());
                std::ops::ControlFlow::Continue(())
            },
        );
        for (word, span) in refs.iter().zip(got) {
            assert_eq!(span, text.find(word).map(|i| i..i + word.len()));
        }
    };
''' +s[b:]
p.write_text(s)
