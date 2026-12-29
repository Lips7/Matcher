from pathlib import Path
root=Path(__file__).resolve().parent
def change(name,edits):
    f=Path('matcher_rs')/name
    s=(root/'base'/f).read_text()
    for marker,replace in edits:
        assert s.count(marker)==1,marker
        s=s.replace(marker,replace)
    (root/'trial'/f).write_text(s)
change('src/compiler/mod.rs',[('    pub(crate) stable_terms: bool,','''    pub(crate) stable_terms: bool,
    pub(crate) source_witness: bool,''')])
change('src/compiler/group.rs',[('                requires_non_ascii: joint','''                // On the source, a folded hit proves its transformed spelling
                // only if the key itself survives normalization. Remapping
                // already rejects every unstable transformed subscriber.
                source_witness: joint
                    && ascii_folded
                    && dictionary.early_witness
                    && crate::views::NORMALIZE_NONEMPTY
                    && (remap
                        || literals
                            .iter()
                            .all(|word| !crate::views::may_change(word, pipeline.bits()))),
                requires_non_ascii: joint''')])
change('src/query/position.rs',[('            // Counted byte-DFA scans can retire repeated spellings once','''            // Keep the separate raw witness plan on larger remapped inputs.
            // A failed source attempt can repeat at most one bounded probe.
            if matches!(goal, Goal::Witness)
                && group.source_witness
                && text.len() <= WITNESS_PROBE
                && (group.raw_words.is_empty() || text.len() <= WITNESS_PREFIX)
            {
                self.source_witness(group, text, scratch)?;
                if crate::views::only_ascii_case_changes(text) {
                    return ControlFlow::Continue(true);
                }
                // An edit may have supplied a missing term or a veto. Start
                // again in the projected view with no speculative nominees.
                scratch.ids.clear();
            }
            // Counted byte-DFA scans can retire repeated spellings once'''),
('    // ASCII case folding changes neither offsets nor word boundaries.', '''    // Each stable folded occurrence survives in the true normalized input.
    // Replacements are nonempty, so separate source occurrences stay distinct.
    // The adjacent scalars supply the exact transformed guard classes. Only
    // a complete positive proof can break before we check for hidden edits.
    #[inline(never)]
    fn source_witness(
        &self,
        group: &Group,
        text: &str,
        scratch: &mut Scratch,
    ) -> ControlFlow<usize> {
        use crate::syntax::{UNCONDITIONAL, boundary};
        scratch.begin_terms(0);
        group.independent_evidence(text, true, |pattern, span| {
            for target in &*group.targets[pattern] {
                if target.scope == Scope::Raw {
                    let changed = match group.raw_words.get(pattern) {
                        Some(Some(raw)) => &text[span.clone()] != raw.as_ref(),
                        _ => text.as_bytes()[span.clone()]
                            .iter()
                            .any(u8::is_ascii_uppercase),
                    };
                    if changed
                        || (target.guard != UNCONDITIONAL
                            && target.guard & boundary::class(text, &span) == 0)
                    {
                        continue;
                    }
                } else if target.guard != UNCONDITIONAL
                    && target.guard & boundary::normalized_class(text, &span) == 0
                {
                    continue;
                }
                if target.threshold == 1 || scratch.count(target.fact, target.threshold) {
                    scratch.ids.notify(self, target.fact, true)?;
                }
            }
            ControlFlow::Continue(())
        })
    }

    // ASCII case folding changes neither offsets nor word boundaries.''')])
