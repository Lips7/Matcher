from pathlib import Path
def replace(name,old,new):
    p=Path('matcher_rs/src',name)
    t=p.read_text()
    assert t.count(old)==1
    p.write_text(t.replace(old,new))
replace('views/projection.rs','''        if std::ptr::eq(stage, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && first.1 - first.0 == 1
            && self.text.len() - first.1 >= 128
            && !super::mapping::may_change(&self.text[first.1..], super::flags::NON_ASCII_NORMALIZE_KEY)
        {''','''        if stage.only_ascii_edits(&self.text, first.0, first.1) {''')
replace("views/mapping/mod.rs","pub(super) fn transform_with(",'''impl Mapping {
    // Every earlier scalar survived unchanged. Once an ASCII lowercase
    // edit proves the copy necessary, test only the remaining non-ASCII keys.
    pub(super) fn only_ascii_edits(&self, text: &str, start: usize, end: usize) -> bool {
        std::ptr::eq(self, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && end - start == 1
            && text.len() - end >= 128
            && !may_change(&text[end..], super::flags::NON_ASCII_NORMALIZE_KEY)
    }
}

pub(super) fn transform_with(''')
replace('views/mapping/mod.rs','''    let mut edit = changes.next()?;
    // Romanization''','''    let mut edit = changes.next()?;
    if stage.only_ascii_edits(text, edit.0, edit.1) {
        return Some(buffer.lowercase(text));
    }
    // Romanization''')
replace('query/literals/first.rs','''            with_projection(group.search_pipeline(text), text, |view| {
                visit_first_literal(group, view, &mut best);
            });''','''            let pipeline = group.search_pipeline(text);
            if pipeline == Transform::NORMALIZE
                && (1024..16 * 1024).contains(&text.len())
                && settled_prefix_literal(group, text, PREFIX_BYTES, &mut best)
            {
                continue;
            }
            with_projection(pipeline, text, |view| {
                visit_first_literal(group, view, &mut best);
            });''')
