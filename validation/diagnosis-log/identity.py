from pathlib import Path
def edit(p,a,b):
    p=Path('matcher_rs',p); t=p.read_text(); assert t.count(a)==1; p.write_text(t.replace(a,b))
edit("src/views/flags.rs","const _: () = assert!(Transform::MASK & NON_ASCII_FOLD == 0);","""pub(crate) const NON_ASCII_NORMALIZE_KEY: u16 = 1 << 14;
const _: () = assert!(Transform::MASK & (NON_ASCII_FOLD | NON_ASCII_NORMALIZE_KEY) == 0);""")
edit("build.rs","            *mask |= flags.bits();","""            *mask |= flags.bits();
            if flags == T::NORMALIZE && !ch.is_ascii() {
                *mask |= flags::NON_ASCII_NORMALIZE_KEY;
            }""")
edit("src/views/projection.rs","""        let first = changes.next()?;
        let (mut output, mut spans) = buffer.take(self.text.len(), stage);
        append_edits(""","""        let first = changes.next()?;
        // The first edit proves the copy is needed. If only ASCII letters
        // can change, lowercasing also preserves every source offset.
        if std::ptr::eq(stage, &NORMALIZE)
            && NORMALIZE_ASCII_LOWERCASE_ONLY
            && first.1 - first.0 == 1
            && self.text.len() - first.1 >= 128
            && !super::mapping::may_change(&self.text[first.1..], super::flags::NON_ASCII_NORMALIZE_KEY)
        {
            return Some(Self {
                text: Cow::Owned(buffer.text.lowercase(&self.text)),
                spans: Vec::new(),
            });
        }
        let (mut output, mut spans) = buffer.take(self.text.len(), stage);
        append_edits(""")
