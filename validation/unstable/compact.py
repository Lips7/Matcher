from pathlib import Path
src=Path('tree/matcher_rs/src')
p=src/'compiler/group.rs'
s=p.read_text().replace('let index = Index::build(&keys, false)?;', '''let (index,folded) = if keys[0].as_bytes()[0] >= 0x80 && let Some(dfa)=Index::small_dense(&keys) {
                        (dfa, false)
                    } else {
                        build_index(pipeline,&keys,&rules,rule_meta,literal_exists,joint)?
                    };''').replace('(index, false)\n                } else {','(index, folded)\n                } else {')
p.write_text(s)
p=src/'search/mod.rs'
s=p.read_text().replace('    pub(crate) fn build_ascii_folded(','''    pub(crate) fn small_dense(words: &[&str]) -> Option<Self> {
        let dfa=Dfa::with_budget(words,false,1<<20)?;
        Some(Self::automaton(words, Backend::Dfa(Box::new(dfa))))
    }

    pub(crate) fn build_ascii_folded(''')
p.write_text(s)
p=src/'query/position.rs'
s=p.read_text().replace('&& group.presence_only\n                && group.ascii_folded','&& group.presence_only\n                && group.raw_words.is_empty()\n                && group.ascii_folded',1)
s=s.replace('let mut prefix = witness && text.len() >= 2 * PREFIX;\n        let mut size = PREFIX;','let mut size = if group.raw_words.is_empty() {PREFIX} else {PREFIX/2};\n        let mut prefix = witness && text.len() >= 2 * size;')
p.write_text(s)
