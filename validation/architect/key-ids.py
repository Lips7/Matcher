from pathlib import Path
def replace(file,old,new):
 p=Path('matcher_rs/src',file+'.rs')
 s=p.read_text()
 assert s.count(old)==1, (file,old)
 p.write_text(s.replace(old,new))
replace('views/mod','''    text.is_ascii() || !may_change(text, flags::NON_ASCII_NORMALIZE_KEY)
}''','''    folded_parts(text).is_none()
}

// Everything before the first non-ASCII key needs at most ASCII lowercase.
#[inline]
pub(crate) fn folded_parts(text: &str) -> Option<(&str, &str)> {
    if text.is_ascii() {
        return None;
    }
    let suffix = mapping::changed_suffix(text, flags::NON_ASCII_NORMALIZE_KEY)?;
    Some((&text[..text.len() - suffix.len()], suffix))
}''')
replace('views/projection','''        if text.is_ascii() {
            return Self::new(text);
        }
        let Some(suffix) =
            super::mapping::changed_suffix(text, super::flags::NON_ASCII_NORMALIZE_KEY)
        else {
            return Self::new(text);
        };
        let offset = text.len() - suffix.len();
        let (mut output, mut spans) = buffer.take(text.len(), &NORMALIZE);
        output.push_str(&text[..offset]);''','''        let Some((prefix, suffix)) = super::folded_parts(text) else {
            return Self::new(text);
        };
        let offset = prefix.len();
        let (mut output, mut spans) = buffer.take(text.len(), &NORMALIZE);
        output.push_str(prefix);''')
replace('views/mod','''impl TextBuffer {
    pub(crate) fn take''','''impl TextBuffer {
    // ID queries do not need the source map built by Projected::folded.
    pub(crate) fn folded(&mut self, prefix: &str, suffix: &str) -> String {
        let mut output = self.take(prefix.len() + suffix.len() + 7);
        output.push_str(prefix);
        output.make_ascii_lowercase();
        let mut cursor = 0;
        for (start, end, value) in mapping::projected_edits(suffix, &mapping::NORMALIZE) {
            output.push_str(&suffix[cursor..start]);
            value.append(&mut output);
            cursor = end;
        }
        output.push_str(&suffix[cursor..]);
        output
    }

    pub(crate) fn take''')
replace('query/literals/mod','''            self.search_pipeline(input)
                .with_literal_view(input, |view| {
                    self.scan_patterns(view, |pattern, _| visit(self.literal_hit(pattern)))
                })''','''            let mut search = |view: &str| {
                self.scan_patterns(view, |pattern, _| visit(self.literal_hit(pattern)))
            };
            if !self.ascii_folded {
                return self.search_pipeline(input).with_literal_view(input, search);
            }
            let Some((prefix, suffix)) = crate::views::folded_parts(input) else {
                return search(input);
            };
            super::SCRATCH.with_borrow_mut(|scratch| {
                let buffer = &mut scratch.projection.text;
                let view = buffer.folded(prefix, suffix);
                let result = search(&view);
                buffer.recycle(std::borrow::Cow::Owned(view));
                result
            })''')
replace('query/literals/first','''            with_projection(group.search_pipeline(text), text, |view| {
                visit_first_literal(group, view, &mut best);
            });''','''            if group.ascii_folded {
                crate::query::SCRATCH.with_borrow_mut(|scratch| {
                    let view = Projected::folded(text, &mut scratch.projection);
                    visit_first_literal(group, &view, &mut best);
                    view.recycle(&mut scratch.projection);
                });
            } else {
                with_projection(group.search_pipeline(text), text, |view| {
                    visit_first_literal(group, view, &mut best);
                });
            }''')
