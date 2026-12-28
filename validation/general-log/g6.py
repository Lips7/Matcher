from pathlib import Path
p=Path('matcher_rs/src/compiler/plan.rs')
s=p.read_text()
s=s.replace('    let mut raw = false;','    let (mut raw, mut transformed) = (false, false);').replace('if rule.transform == pipeline {\n            continue;', 'if rule.transform == pipeline {\n            transformed |= !crate::syntax::is_direct(terms);\n            continue;').replace('        raw = true;\n    }\n    raw.then_some(pipeline)','''        raw |= !crate::syntax::is_direct(terms);
    }
    // A direct group can answer independently, often on its first hit.
    (raw && transformed).then_some(pipeline)''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/mod.rs')
s=p.read_text().replace('        let evaluation_plan =\n            EvaluationPlan::build','        let mut evaluation_plan =\n            EvaluationPlan::build')
a=s.index('        // Preserve the two fact')
b=s.index('        while let Some((pipeline,',a)
s=s[:a]+'''        let mut layout = facts::Layout::new(scopes, if literal_exists { 0 } else { terms.len() });
        let mut groups = Vec::with_capacity(pipelines.len());
        // Keep separate groups available until the combined index fits.
        // They can stop delivering repeated terms to long subscriber lists.
        if let EvaluationPlan::JointFold(pipeline) = evaluation_plan {
            let source = RuleInput { rules: &rules, parsed: &parsed, plan: &evaluation_plan };
            let ids = (0..rules.len()).collect();
            if let Ok((group, _)) = Group::build(pipeline, ids, &source, false, None, &mut layout, None)
                && group.targets.iter().all(|list| list.len() < SHARED_FACT_FANOUT)
            {
                groups.push(group);
                pipelines.clear();
            } else {
                evaluation_plan = EvaluationPlan::General;
                layout.restart();
            }
        }
        let source = RuleInput {
            rules: &rules,
            parsed: &parsed,
            plan: &evaluation_plan,
        };
'''+s[b:]
s=s.replace('pub(crate) struct Evidence {','const SHARED_FACT_FANOUT: usize = 8;\n\npub(crate) struct Evidence {')
p.write_text(s)
p=Path('matcher_rs/src/compiler/group.rs')
s=p.read_text().replace('                const SHARED_FACT_FANOUT: usize = 8;\n','').replace('>= SHARED_FACT_FANOUT','>= super::SHARED_FACT_FANOUT')
p.write_text(s)
p=Path('matcher_rs/src/compiler/facts.rs')
s=p.read_text().replace('    // Local anchors never','''    pub(super) fn restart(&mut self) {
        self.terms.clear();
        self.fanout.clear();
    }

    // Local anchors never''')
p.write_text(s)
