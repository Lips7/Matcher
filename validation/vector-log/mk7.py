from pathlib import Path
p=Path("matcher_rs/src/search/batch.rs")
t=p.read_text()
t=t.replace("""    pub(crate) fn first<'a, T>""","""    pub(crate) fn exists<'a>(&self, texts: &[&str], output: &mut [bool], skip: impl Fn()->Option<BatchFilter<'a>>) {
        self.scan::<false>(texts, skip, |_, id, _, _, _| {
            output[id] = true;
            true
        });
    }

    pub(crate) fn first<'a, T>""")
p.write_text(t)
p=Path('matcher_rs/src/query/batch.rs')
p.write_text(p.read_text().replace('batch.first(texts, output, || rules.batch_filter(), |_| true);','batch.exists(texts, output, || rules.batch_filter());'))
