from pathlib import Path
e=Path(__file__).resolve().parent
s=(e/'position-base.rs').read_text()
a=s.index("        // A prefix may settle a positive witness.")
b=s.index("            // The folded DFA",a)
s=s[:a]+"""        // Grow witness windows until a positive rule settles. A possible
        // veto still requires evidence from the entire document.
        const PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
        let mut prefix = witness && text.len() >= 2 * PREFIX;
        let mut size = PREFIX;
        let mut tail = text;
        let mut consumed = 0;
        scratch.positions.clear();
        scratch.begin_terms(0);
        loop {
            let input = if prefix {
                &tail[..tail.floor_char_boundary(size)]
            } else {
                tail
            };
"""+s[b:]
s=s.replace("""            scratch.positions.clear();
            scratch.begin_terms(0);
""","",1)
s=s.replace("""                let source = view.original(span.clone());
                for target""","""                let source = view.original(span.clone());
                // Defer the last source scalar of each window until the
                // right neighbor is available. Count every expansion once.
                if source.end <= consumed || (prefix && source.end == input.len()) {
                    return ControlFlow::Continue(());
                }
                for target""",1)
s=s.replace("text[source.clone()] != view.text", "input[source.clone()] != view.text",1)
s=s.replace("text.as_bytes()[source.clone()]","input.as_bytes()[source.clone()]",1)
s=s.replace("(text, &source)","(input, &source)",1)
s=s.replace("""            view.recycle(&mut scratch.projection);
            found?;""","""            let identity = view.has_identity_offsets();
            view.recycle(&mut scratch.projection);
            found?;""",1)
s=s.replace("""            scratch.ids.clear();
            prefix = false;
""","""            let width = group.index.max_pattern_len();
            if group.pipeline == Transform::NORMALIZE
                && crate::views::NORMALIZE_NONEMPTY
                && width <= crate::search::MAX_OVERLAP_PATTERN
            {
                // Retain a crossing pattern and one left neighbor. Each
                // normalized byte consumes at most one UTF-8 scalar.
                let keep = (if identity { width } else { 4 * width }) + 4;
                let skip = input.floor_char_boundary(input.len().saturating_sub(keep));
                tail = &tail[skip..];
                consumed = input.len() - skip - 1;
                size = size.saturating_mul(2);
                prefix = tail.len() > size;
            } else {
                // Deletions may bridge an unbounded gap in the source.
                scratch.ids.clear();
                scratch.begin_terms(0);
                prefix = false;
            }
""",1)
Path('matcher_rs/src/query/position.rs').write_text(s)
