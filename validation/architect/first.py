import difflib, subprocess
name = 'matcher_rs/src/query/literals/first.rs'
s = subprocess.check_output(['git', '-C', '/workspace/Matcher', 'show', '3218111:' + name], text=True)
i = s.index('            let pipeline = group.search_pipeline(text);\n            // Only probe')
j = s.index('                visit_first_literal(group, view, &mut best);', i)
p = s[:i]+'''            // Streaming and shift scans already stop early. A folded DFA
            // can settle a prefix before checking the rest of the input
            // for normalization keys, even when it needs no projection.
            let minimum = if group.ascii_folded { 4 * PREFIX_BYTES } else { MIN_BLOCK_BYTES };
            if group.pipeline == Transform::NORMALIZE
                && (minimum..LONG_PREFIX_THRESHOLD).contains(&text.len())
                && !text.is_ascii()
                && settled_prefix_literal(group, text, PREFIX_BYTES, &mut best)
            {
                continue;
            }
            with_projection(group.search_pipeline(text), text, |view| {
'''+s[j:]
print(''.join(difflib.unified_diff(s.splitlines(True),p.splitlines(True),fromfile='a/'+name,tofile='b/'+name)), end='')
