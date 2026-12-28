from pathlib import Path
p=Path("matcher_rs/src/search/batch.rs")
t=p.read_text().replace("}\nimpl BatchFilter","}\n\nimpl BatchFilter")
t=t.replace("    let filter=filter();", """    // Only the drain needs this information. Keep the four-row loop
    // independent of the filter, including batches of early hits.
    let filter = filter();""")
t=t.replace("        let use_filter =", """        // Long suffixes can race independent windows. When using a
        // vector filter, keep the short probe used for single witnesses.
        let use_filter =""")
t=t.replace("        let tail = &rest[probe", """        // Preserve every possible crossing start. The filter only
        // skips starts already ruled out, leaving any partial SIMD
        // block and the first candidate to the DFA.
        let tail = &rest[probe""")
t=t.replace('skip: impl Fn()->Option<BatchFilter', 'filter: impl Fn()->Option<BatchFilter').replace('texts, skip,','texts, filter,').replace('prepare_witnesses(dfa, skip,','prepare_witnesses(dfa, filter,')
t=t.replace('    pub(crate) fn first<', '    pub(crate) fn first<')
p.write_text(t)
p=Path("matcher_rs/src/search/window.rs")
p.write_text(p.read_text().replace("    pub(super) fn skip(", """    // A later anchor may belong to a literal starting up to max_offset
    // bytes earlier. Leave that prefix to the DFA.
    pub(super) fn skip("""))
