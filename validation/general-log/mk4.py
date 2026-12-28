from pathlib import Path
p=Path('matcher_rs/src/compiler/mod.rs')
s=p.read_text()
s=s[:s.index('        let fold = if')] + s[s.index('        let mut groups = Vec::with_capacity'):]
s=s.replace('''        let input = if let Some(group) = fold {
            InputPlan::JointFold(group)
        } else if groups.iter()''','''        let input = if groups.iter()''')
s=s.replace('''        let source = RuleInput {''','''        // Preserve the two fact namespaces, but build just one search index.
        if evaluation_plan == EvaluationPlan::JointFold {
            pipelines.clear();
            pipelines.insert(Transform::NORMALIZE, ((0..rules.len()).collect(), false));
        }
        let source = RuleInput {''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/group.rs')
s=p.read_text().replace('''        let direct_majority = !literal_exists && direct_count > rules.len() / 2;''','''        let joint = matches!(source.plan, EvaluationPlan::JointFold);
        let direct_majority = !joint && !literal_exists && direct_count > rules.len() / 2;''').replace('''        let guarded_rules = (build_targets''','''        let guarded_rules = (!joint && build_targets''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/plan.rs')
s=p.read_text().replace('''    SingleVeto(Box<str>),''','''    SingleVeto(Box<str>),
    JointFold,''')
s=s.replace('''        } else if group_count == 1 && !has_vetoes {''','''        } else if group_count == 2 && joint_fold_eligible(rules, parsed) {
            EvaluationPlan::JointFold
        } else if group_count == 1 && !has_vetoes {''')
s=s.replace('''impl EvaluationPlan {''','''// A guard or alternatives prevent a complete local anchor plan. For
// these expressions, an exact index in the normalized view can also find
// every raw occurrence if all raw alternatives survive normalization.
// Bound the work to verify a raw hit even on overlapping long runs.
fn joint_fold_eligible(rules: &[CompiledRule], parsed: &[Parsed<'_>]) -> bool {
    let mut complex = false;
    for (rule, terms) in rules.iter().zip(parsed) {
        if !matches!(rule.transform, Transform::NONE | Transform::NORMALIZE) {
            return false;
        }
        for segment in terms.iter() {
            complex |= segment.alternatives.len() > 1;
            for term in segment.alternatives.iter() {
                complex |= term.guard != UNCONDITIONAL;
                if rule.transform == Transform::NONE
                   && (term.literal.len() > crate::search::MAX_OVERLAP_PATTERN
                       || crate::views::may_change(&term.literal, Transform::NORMALIZE.bits()))
                {
                    return false;
                }
            }
        }
    }
    complex
}

impl EvaluationPlan {''')
s=s.replace('''    #[inline]
    pub(crate) fn deferred_veto''','''    #[inline]
    pub(crate) fn joint_fold(&self) -> Option<&Group> {
        (self.evaluation_plan == EvaluationPlan::JointFold).then(|| &self.groups[0])
    }

    #[inline]
    pub(crate) fn deferred_veto''')
p.write_text(s)
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text().replace('compiler::{Compiled, Group, Scope}', 'compiler::{Compiled, Evidence, Group, Scope}')
a=s.index('        let probe = witness')
b=s.index('    #[inline(never)]\n    fn joined_views',a)
s=s[:a]+'''        // A prefix may settle a positive witness. Unresolved counts and
        // vetoes restart from scratch to include terms crossing the cut.
        const PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
        let mut prefix = witness && text.len() >= 2 * PREFIX;
        loop {
            let input = if prefix { &text[..text.floor_char_boundary(PREFIX)] } else {text};
            let transform = if !input.is_ascii() && !crate::views::may_change(input, Transform::NORMALIZE.bits()) {
                Transform::NONE
            } else {Transform::NORMALIZE};
            let view = transform.projected_with(input, &mut scratch.projection);
            scratch.positions.clear();
            scratch.begin_terms(0);
            let found = group.index.evidence(&view.text, witness, |pattern, span| {
                let source = view.original(span.clone());
                for target in &*group.targets[pattern] {
                    let (haystack, range) = if target.scope == Scope::Raw {
                        if matches!(view.text, Cow::Owned(_)) && text[source.clone()] != view.text[span.clone()] { continue; }
                        (text,&source)
                    } else {
                        (&*view.text,&span)
                    };
                    // A right boundary at the cut is not conclusive.
                    if target.guard != UNCONDITIONAL && ((prefix && range.end == haystack.len()) || target.guard & boundary::class(haystack, range) == 0) { continue; }
                    if positions {
                        scratch.record_position(target,&source);
                    } else if target.threshold == 1 || scratch.count(target.fact, target.threshold) {
                        scratch.ids.notify(self,target.fact,witness)?;
                    }
                }
                ControlFlow::Continue(())
            });
            view.recycle(&mut scratch.projection);
            found?;
            if !prefix {break;}
            scratch.ids.clear();
            prefix = false;
        }
        scratch.finish_positions();
        ControlFlow::Continue(true)
    }

'''+s[b:]
a=s.index('                // At threshold one each occurrence')
b=s.index('                if direct && crossed',a)
body=s[a:b].replace('let crossed = if segment','if segment').replace('scratch.', 'self.').replace('scratch\n','self\n').rstrip().removesuffix(';')
s=s[:a]+'''                let crossed = scratch.record_position(segment,source);
'''+s[b:]
a=s.index('        for (fact, proof) in scratch.positions.drain()')
b=s.index('        ControlFlow::Continue(())\n    }\n}',a)
drain=s[a:b].replace('scratch.', 'self.')
s=s[:a]+'''        scratch.finish_positions();
        ControlFlow::Continue(())
    }
}

impl Scratch {
    fn record_position(&mut self, segment: &Evidence, source: &Range<usize>) -> bool {
'''+body+'''
    }

    fn finish_positions(&mut self) {
'''+drain+'''    }
}'''+s[b+len('        ControlFlow::Continue(())\n    }\n}'):]
p.write_text(s)
