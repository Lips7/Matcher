from pathlib import Path
e=Path(__file__).resolve().parent
s=(e/'position-base.rs').read_text()
a=s.index("        // A prefix may settle a positive witness.")
b=s.index("            // The folded DFA",a)
s=s[:a]+"""        // Grow witness scans in windows. A rule may finish early without
        // projecting the rest of the document.
        const PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
        let mut limit = if witness && text.len() >= 2 * PREFIX {
            PREFIX
        } else {
            text.len()
        };
        let mut start = 0;
        let mut consumed = 0;
        scratch.positions.clear();
        scratch.begin_terms(0);
        loop {
            let end = text.floor_char_boundary(limit);
            let input = &text[start..end];
            let prefix = end < text.len();
"""+s[b:]
s=s.replace("""            scratch.positions.clear();
            scratch.begin_terms(0);
""","",1)
s=s.replace("""                let source = view.original(span.clone());
                for target""","""                let source = view.original(span.clone());
                // A cut may leave a right guard undecided. Defer every hit
                // on the last source scalar, including partial expansions.
                if source.end <= consumed || (prefix && source.end == input.len()) {
                    return ControlFlow::Continue(());
                }
                for target""",1)
s=s.replace("text[source.clone()] != view.text", "input[source.clone()] != view.text",1)
s=s.replace("text.as_bytes()[source.clone()]","input.as_bytes()[source.clone()]",1)
s=s.replace("(text, &source)","(input, &source)",1)
s=s.replace("""                    // A right boundary at the cut is not conclusive.
                    if target.guard != UNCONDITIONAL
                        && ((prefix && range.end == haystack.len())
                            || target.guard & boundary::class(haystack, range) == 0)
""","""                    if target.guard != UNCONDITIONAL
                        && target.guard & boundary::class(haystack, range) == 0
""",1)
s=s.replace("""            scratch.ids.clear();
            prefix = false;
""","""            let width = group.index.max_pattern_len();
            if group.pipeline == Transform::NORMALIZE
                && crate::views::NORMALIZE_NONEMPTY
                && width <= crate::search::MAX_OVERLAP_PATTERN
            {
                // Each source scalar emits at least one projected byte.
                // Retain a whole crossing pattern and its left neighbor.
                start = text.floor_char_boundary(end.saturating_sub(4 * (width + 1)));
                consumed = end - start - 1;
                limit = text.len().min(limit.saturating_mul(2));
            } else {
                // A scalar deletion could bridge an unbounded source gap.
                scratch.ids.clear();
                scratch.begin_terms(0);
                limit = text.len();
            }
""",1)
Path('matcher_rs/src/query/position.rs').write_text(s)
