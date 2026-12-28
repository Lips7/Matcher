from pathlib import Path
src=Path('matcher_rs/src')
p=src/'compiler/group.rs'
s=p.read_text().replace('build_index(pipeline, &literals, &rules, rule_meta, literal_exists)?','build_index(pipeline, &literals, &rules, rule_meta, literal_exists, joint)?')
s=s.replace('    literal_only: bool,\n) -> Result<(Index, bool), MatcherError> {','    literal_only: bool,\n    joint: bool,\n) -> Result<(Index, bool), MatcherError> {')
s=s.replace('''        && rules
            .iter()
            .all(|&id| metadata[id].transform == Transform::NORMALIZE)
''','''        && (joint || rules
            .iter()
            .all(|&id| metadata[id].transform == Transform::NORMALIZE))
''')
p.write_text(s)
p=src/'compiler/mod.rs'
s=p.read_text().replace('    ascii_folded: bool,','    pub(crate) ascii_folded: bool,')
p.write_text(s)
p=src/'query/position.rs'
s=p.read_text().replace('''            let transform =
                if !input.is_ascii() && !crate::views::may_change(input, group.pipeline.bits()) {
                    Transform::NONE
                } else {
                    group.pipeline
                };''','''            // The folded DFA maps ASCII case in its byte classes. This
            // preserves all boundaries and offsets when no other edit is needed.
            let borrow = if group.ascii_folded {
                input.is_ascii() || !crate::views::may_change(input, crate::views::NON_ASCII_FOLD)
            } else {
                !input.is_ascii() && !crate::views::may_change(input, group.pipeline.bits())
            };
            let transform = if borrow { Transform::NONE } else { group.pipeline };''')
s=s.replace('''                        if matches!(view.text, Cow::Owned(_))
                            && text[source.clone()] != view.text[span.clone()]
                        {''','''                        // A folded index contains only lowercase or nonletter
                        // ASCII bytes. A borrowed raw hit is exact iff none
                        // of its letters needed folding.
                        if if matches!(view.text, Cow::Owned(_)) {
                            text[source.clone()] != view.text[span.clone()]
                        } else {
                            group.ascii_folded && text.as_bytes()[source.clone()].iter().any(u8::is_ascii_uppercase)
                        } {''')
p.write_text(s)
