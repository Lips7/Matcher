from pathlib import Path
import sys
variant=sys.argv[1]
assert variant in ('cert14','direct14')
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text()
at=s.index('            // Counted byte-DFA scans')
s=s[:at]+'''            // Short witnesses fit in a single pass. On larger remapped
            // inputs keep the separate raw witness plan.
            if matches!(goal, Goal::Witness)
                && group.ascii_folded
                && group.early_witness
                && text.len() <= WITNESS_PROBE
                && (group.raw_words.is_empty() || text.len() <= WITNESS_PREFIX)
'''+('''                && crate::views::only_ascii_case_changes(text)
''' if variant=='cert14' else '')+'''            {
                self.folded_witness(group, text, scratch)?;
                return ControlFlow::Continue(true);
            }
'''+s[at:]
at=s.index('    // ASCII case folding changes neither')
code='''    // No caller needs positions. Keep raw verification local to its
    // subscribers and count each threshold in the order of its own key.
    #[inline(never)]
    fn folded_witness(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
    ) -> ControlFlow<usize> {
        use crate::syntax::{UNCONDITIONAL, boundary};
        scratch.begin_terms(0);
'''
if variant=='cert14':
    code+='''        group.independent_evidence(text, true, |pattern, span| {
            for target in &*group.targets[pattern] {
                if target.scope == Scope::Raw {
                    let changed = match group.raw_words.get(pattern) {
                        Some(Some(raw)) => &text[span.clone()] != raw.as_ref(),
                        _ => text.as_bytes()[span.clone()].iter().any(u8::is_ascii_uppercase),
                    };
                    if changed { continue; }
                }
                if target.guard != UNCONDITIONAL
                    && target.guard & boundary::class(text, &span) == 0 {
                    continue;
                }
'''
else:
    code+='''        let view = Projected::folded(text, &mut scratch.projection);
        let found = group.independent_evidence(&view.text, true, |pattern, span| {
            for target in &*group.targets[pattern] {
                if target.scope == Scope::Raw {
                    let source = view.original(span.clone());
                    let changed = match group.raw_words.get(pattern) {
                        Some(Some(raw)) => &text[source.clone()] != raw.as_ref(),
                        _ if matches!(view.text, Cow::Owned(_)) => text[source.clone()] != view.text[span.clone()],
                        _ => text.as_bytes()[source.clone()].iter().any(u8::is_ascii_uppercase),
                    };
                    if changed || (target.guard != UNCONDITIONAL
                        && target.guard & boundary::class(text, &source) == 0) {
                        continue;
                    }
                } else if target.guard != UNCONDITIONAL
                    && target.guard & boundary::class(&view.text, &span) == 0 {
                    continue;
                }
'''
code+='''                if target.threshold == 1 || scratch.count(target.fact, target.threshold) {
                    scratch.ids.notify(self, target.fact, true)?;
                }
            }
            ControlFlow::Continue(())
        })'''
if variant=='direct14':
    code+=''';
        view.recycle(&mut scratch.projection);
        found'''
p.write_text(s[:at]+code+'\n    }\n\n'+s[at:])
p=Path('matcher_rs/tests/unit/query/evaluate.rs')
p.write_text(p.read_text().replace('assert!(group.source_witness);','assert!(group.ascii_folded && group.early_witness);').replace('folded_source_witness_checks_both_edges_and_discards_speculative_evidence','folded_witness_checks_both_edges_and_matches_the_full_scan'))
