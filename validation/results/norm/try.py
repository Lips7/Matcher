from pathlib import Path
p=Path('matcher_rs/src/search/plan.rs')
s=p.read_text().replace('if !literal.is_ascii()\n            || !literal.bytes().any','if !literal.bytes().any')
s=s.replace('        starts |= 1u128 << literal.as_bytes()[0];','''        let first = literal.as_bytes()[0];
        if first.is_ascii() {
            starts |= 1u128 << first;
        }''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/input.rs')
p.write_text(p.read_text().replace('|| (self.ascii_folded && text.is_ascii())','''|| (self.ascii_folded
                && (text.is_ascii()
                    || !crate::views::may_change(text, crate::views::NON_ASCII_NORMALIZE_KEY)))'''))
p=Path('matcher_rs/src/views/mod.rs')
p.write_text(p.read_text().replace('use flags::NON_ASCII_FOLD;', 'use flags::{NON_ASCII_FOLD, NON_ASCII_NORMALIZE_KEY};'))
