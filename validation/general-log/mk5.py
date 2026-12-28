from pathlib import Path
p=Path('matcher_rs/src/compiler/plan.rs')
s=p.read_text().replace('    JointFold,','    JointFold(Transform),')
a=s.index('// A guard or alternatives')
b=s.index('impl EvaluationPlan {',a)
s=s[:a]+'''// A guard or alternatives prevent a complete local anchor plan. Otherwise
// retain the independent groups and their early exits on dense input.
fn joint_fold(rules: &[CompiledRule], parsed: &[Parsed<'_>]) -> Option<Transform> {
    let pipeline = rules.iter().find(|r| !r.transform.is_empty())?.transform;
    if pipeline.spaced() || pipeline.contains(Transform::DELETE)
        || !parsed.iter().flat_map(|s| s.iter()).any(|segment| {
            segment.alternatives.len() > 1 || segment.alternatives[0].guard != UNCONDITIONAL
        })
    {
        return None;
    }

    // Only raw rules need a stability proof. The parser already transformed
    // the others, and Group::build indexes those bytes without another fold.
    // Bound the cost of raw verification even on long overlapping runs.
    let mut raw = false;
    for (rule, terms) in rules.iter().zip(parsed) {
        if rule.transform == pipeline {
            continue;
        }
        if rule.transform != Transform::NONE || terms.iter().flat_map(|s|s.alternatives.iter()).any(|term| {
            term.literal.len() > crate::search::MAX_OVERLAP_PATTERN ||
                crate::views::may_change(&term.literal, pipeline.bits())
        }) {
            return None;
        }
        raw = true;
    }
    raw.then_some(pipeline)
}

'''+s[b:]
s=s.replace('''        } else if group_count == 2 && joint_fold_eligible(rules, parsed) {
            EvaluationPlan::JointFold''','''        } else if group_count == 2 && let Some(pipeline) = joint_fold(rules, parsed) {
            EvaluationPlan::JointFold(pipeline)''')
s=s.replace('''        (self.evaluation_plan == EvaluationPlan::JointFold).then(|| &self.groups[0])''','''        matches!(self.evaluation_plan, EvaluationPlan::JointFold(_)).then(|| &self.groups[0])''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/mod.rs')
s=p.read_text().replace('''        if evaluation_plan == EvaluationPlan::JointFold {''','''        if let EvaluationPlan::JointFold(pipeline) = evaluation_plan {''').replace('''pipelines.insert(Transform::NORMALIZE, ((0..rules.len()).collect(), false));''','''pipelines.insert(pipeline, ((0..rules.len()).collect(), false));''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/group.rs')
s=p.read_text().replace('matches!(source.plan, EvaluationPlan::JointFold);','matches!(source.plan, EvaluationPlan::JointFold(_));')
p.write_text(s)
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text().replace('''    // A raw subscriber's terms contain no scalar changed by normalization.
    // Every raw hit is therefore present in the transformed index. Verify its
    // bytes and any boundaries in the source before accepting it there.''','''    // Scalar folds concatenate replacements. Every raw hit therefore
    // survives in the transformed input. Verify its bytes and any boundaries
    // in the source to reject extra hits created by folds and deletions.''')
s=s.replace('''            let transform = if !input.is_ascii()
                && !crate::views::may_change(input, Transform::NORMALIZE.bits())
            {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };''','''            let transform = if !input.is_ascii()
                && !crate::views::may_change(input, group.pipeline.bits())
            {
                Transform::NONE
            } else {
                group.pipeline
            };''')
p.write_text(s)
