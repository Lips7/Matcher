from pathlib import Path
import sys
f=Path('/workspace/scratch/flow')
root=f/'shared/matcher_rs/src/search'
mode=int(sys.argv[1])
src=Path('matcher_rs/src/search')
p=(root/'batch.rs').read_text()
q=(root/'lanes.rs').read_text()
a=p.index('    cursors:',p.index('fn prepare_witnesses'))
p=p[:a]+'''    checked: usize,
'''+p[a:]
p=p.replace('if !dfa.can_split(rest.len().saturating_sub(minimum)) {','''if !dfa.can_split(rest.len().saturating_sub(minimum))
            || (checked > 0 && (dfa.max_pattern_len() > checked || rest.len() < 16 * dfa.max_pattern_len())) {''')
p=p.replace('let probe = if use_filter.is_some()', 'let probe = if checked > 0 { checked } else if use_filter.is_some()')
p=p.replace('rest[..probe].iter()', 'rest[checked..probe].iter()')
p=p.replace('prepare_witnesses(dfa, filter, &mut','prepare_witnesses(dfa, filter, 0, &mut')
p=p.replace('const PROBE: usize = 4 *','const PROBE: usize = 1 *')
a=p.index('            // If a full probe')
b=p.index('        }\n    }\n}',a)
p=p[:a]+'''            if !ORDERED && pos == PROBE {
                prepare_witnesses(dfa, &filter, pos, &mut cursors, &mut bytes);
            }
            for bytes in &mut bytes {
                if !bytes.is_empty() {
                    *bytes = &bytes[pos..];
                }
            }
'''+p[b:]
p=p.replace('if !dfa.can_split(rest.len().saturating_sub(minimum))','if !dfa.can_split(rest.len().saturating_sub(minimum))')
p=p.replace('dfa.max_pattern_len())) {\n            continue;', 'dfa.max_pattern_len())) {\n            if !rest.is_empty() { *rest = &rest[checked..]; }\n            continue;')
p=p.replace('&mut cursors, &mut bytes);\n            }\n            for bytes','&mut cursors, &mut bytes);\n                continue;\n            }\n            for bytes')
p=p.replace('let tail = &rest[probe - (dfa.max_pattern_len() - 1)..];','''let tail = if checked != 0 && rest.len() >= MIN_BLOCK_BYTES { *rest } else {&rest[probe - (dfa.max_pattern_len() - 1)..]};''')
q=q[:q.index('    // Search the final cache')]+q[q.index('    // Select a suffix'):]
(src/'lanes.rs').write_text(q)
(src/'batch.rs').write_text(p)
if mode>=2:
    p=(root/'batch.rs').read_text()
    q=(root/'lanes.rs').read_text()
    if mode==2:
        p=p.replace('let dfa = self.dfa;', '''let dfa = self.dfa;
        let selected = if ORDERED { None } else {filter()};
        let probe = if selected.is_some() { super::MAX_OVERLAP_PATTERN } else { 4 * super::MAX_OVERLAP_PATTERN };''').replace('len.min(PROBE)', 'len.min(probe)')
        p=p.replace('if !ORDERED && pos == PROBE && dfa.max_pattern_len() <= PROBE / WINDOWS {','if !ORDERED && pos == probe && dfa.max_pattern_len() <= PROBE / WINDOWS {')
        p=p.replace('if bytes[lane].len() >= minimum {','''let m = dfa.max_pattern_len();
                    if let Some(f) = selected.as_ref() && (128..MIN_BLOCK_BYTES).contains(&bytes[lane].len()) {
                        let tail = &bytes[lane][pos - (m-1)..];
                        let count = f.skip(tail);
                        if count >= m {
                            cursors[lane].reset();
                            bytes[lane] = &tail[count..];
                        } else {
                            bytes[lane] = &bytes[lane][pos..];
                        }
                    } else if bytes[lane].len() >= minimum {''')
        p=p.replace('''                        bytes[lane] = &[];
                    }
                }
            }
            for bytes''','''                        bytes[lane] = &[];
                    } else if !bytes[lane].is_empty() {
                        bytes[lane] = &bytes[lane][pos..];
                    }
                }
                continue;
            }
            for bytes''')
    (src/'lanes.rs').write_text(q)
    (src/'batch.rs').write_text(p)
if mode>=3:
    p=(root/'batch.rs').read_text()
    q=(root/'lanes.rs').read_text()
    p=p.replace('if let Some((state, end)) = dfa.witness_middle(bytes[lane], pos) {','''let input = bytes[lane];
                        let base = if input.len() < MIN_BLOCK_BYTES && let Some(f) = filter() {
                            let tail = &input[pos - (dfa.max_pattern_len()-1)..];
                            f.skip(tail)
                        } else {0};
                        if let Some((state, end)) = dfa.witness_middle(&input[base..], pos) {''')
    p=p.replace('texts[row].len() - bytes[lane].len() + end,','texts[row].len() - bytes[lane].len() + base + end,')
    (src/'lanes.rs').write_text(q)
    (src/'batch.rs').write_text(p)
if mode>=4:
    p=p.replace('f.skip(tail)','f.skip(tail).min(input.len() - pos - super::MAX_OVERLAP_PATTERN)')
    (src/'batch.rs').write_text(p)
