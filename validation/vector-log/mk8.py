from pathlib import Path
p=Path('matcher_rs/src/search/batch.rs')
t=p.read_text()
begin=t.index('    let filter = filter();')
end=t.index('        for (i, &b) in rest[..probe]',begin)
t=t[:begin]+'''    let mut filter = std::cell::OnceCell::new();
    let minimum = dfa.max_pattern_len().max(super::MAX_OVERLAP_PATTERN);
    'row: for (cursor, rest) in cursors.iter_mut().zip(bytes) {
        if !dfa.can_split(rest.len().saturating_sub(minimum)) {
            continue;
        }
        // Long suffixes can race independent windows. When using a
        // vector filter, keep the short probe used for single witnesses.
        let use_filter = if rest.len() < MIN_BLOCK_BYTES {
            filter.get_or_init(&select).as_ref()
        } else {
            None
        };
        let probe = if use_filter.is_some() {
            dfa.max_pattern_len().max(16)
        } else {
            minimum
        };
'''+t[end:]
p.write_text(t.replace('    let mut filter = std::cell::OnceCell::new();','    let filter = std::cell::OnceCell::new();').replace('    filter: impl Fn() -> Option<BatchFilter<', '    select: impl Fn() -> Option<BatchFilter<',1))
