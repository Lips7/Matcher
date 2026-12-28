import difflib, subprocess
name = 'matcher_rs/src/query/literals/first.rs'
s = subprocess.check_output(['git', '-C', '/workspace/Matcher', 'show', '3218111:' + name], text=True)
i = s.index('            let pipeline = group.search_pipeline(text);\n            // Only probe')
p = s[:i]+'''            // A folded index can settle the prefix before classifying the
            // whole input. On a miss keep only possible crossing starts.
            if group.ascii_folded
                && group.pipeline == Transform::NORMALIZE
                && (4 * PREFIX_BYTES..LONG_PREFIX_THRESHOLD).contains(&text.len())
                && !text.is_ascii()
            {
                let cut = text.floor_char_boundary(PREFIX_BYTES);
                let (prefix, rest) = text.split_at(cut);
                if crate::views::only_ascii_case_changes(prefix) {
                    let width = group.index.max_pattern_len();
                    if let Some(hit) = group.index.earliest_pattern(prefix)
                        && (hit.start == 0 || hit.start + width <= cut)
                    {
                        consider(hit.pattern, hit.start..hit.end);
                        continue;
                    }
                    if crate::views::only_ascii_case_changes(rest) {
                        let from = text.ceil_char_boundary(cut.saturating_sub(width - 1));
                        if let Some(hit) = group.index.earliest_pattern(&text[from..]) {
                            consider(hit.pattern, from + hit.start..from + hit.end);
                        }
                        continue;
                    }
                }
            }
'''+s[i:]
print(''.join(difflib.unified_diff(s.splitlines(True),p.splitlines(True),fromfile='a/'+name,tofile='b/'+name)), end='')
