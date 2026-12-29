"""Convert compact.patch to a third-group plan for exhaustive calls only."""
from pathlib import Path
import subprocess
src=Path('tree/matcher_rs/src')
def orig(p):
 return subprocess.check_output(['git','-C','tree','show','HEAD:'+str(p.relative_to('tree'))]).decode()
p=src/'compiler/plan.rs'
s=orig(p).replace('fn joint_fold(rules: &[CompiledRule], parsed: &[Parsed<\'_>])',"""pub(super) fn joint_fold<const REMAP: bool>(rules: &[CompiledRule], parsed: &[Parsed<'_>])""").replace('|| crate::views::may_change(&term.literal, pipeline.bits())','|| (!REMAP && crate::views::may_change(&term.literal, pipeline.bits()))').replace(' = joint_fold(rules, parsed)',' = joint_fold::<false>(rules, parsed)')
assert 'joint_fold::<false>' in s
p.write_text(s)
p=src/'compiler/input.rs'
s=orig(p).replace('    Identity(Box<InputViews>),','    Identity(Box<InputViews>),\n    Remapped(Box<Group>),')
s=s.replace('        let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());','''        // Keep the small independent groups for early witnesses. Spend
        // the merged index budget on one normalized full scan instead.
        if let [raw, normalized] = groups
            && raw.pipeline == Transform::NONE
            && normalized.pipeline == Transform::NORMALIZE
            && crate::views::NORMALIZE_NONEMPTY
            && super::plan::joint_fold::<true>(rules, parsed) == Some(Transform::NORMALIZE)
        {
            let remapped = super::RuleInput {
                plan: &super::EvaluationPlan::JointFold {
                    pipeline: Transform::NORMALIZE,
                    early: false,
                },
                ..*source
            };
            return match Group::build(
                Transform::NORMALIZE, (0..rules.len()).collect(), &remapped, false,
                None, layout, Some(groups)
            ) {
                Ok((group,_)) if super::plan::prefer_joint(&remapped,layout.max_fanout(),&group) =>
                    Self::Remapped(Box::new(group)),
                _ => Self::Separate,
            };
        }
        let bits = groups.iter().fold(0, |bits, g| bits | g.pipeline.bits());''')
s=s.replace('    // A normalization pair can check ordinary coverage','''    pub(crate) fn remapped(&self) -> Option<&Group> {
        match &self.input {
            InputPlan::Remapped(group) => Some(group),
            _ => None,
        }
    }

    // A normalization pair can check ordinary coverage''')
p.write_text(s)
p=src/'compiler/group.rs'
s=p.read_text().replace('        let direct_majority =','        let remap = joint && merge.is_some();\n        let direct_majority =',1)
s=s.replace('                if chunk.len() >= super::SHARED_FACT_FANOUT','                if !remap && chunk.len() >= super::SHARED_FACT_FANOUT').replace('if matches!(source.plan, EvaluationPlan::JointFold { remap: true, .. }) {','if remap {')
s=s.replace('                    route_slots.resize(literals.len(), None);\n                    let mut rows =','                    let mut rows =').replace('for ((&word, targets), slot) in literals\n                        .iter()\n                        .zip(evidence.drain(..))\n                        .zip(route_slots.drain(..))','for (&word,targets) in literals.iter().zip(evidence.drain(..))')
s=s.replace('rows.push((key, raw, targets, slot));','rows.push((key, raw, targets));').replace('.map(|(_, raw, targets, slot)| {','.map(|(_, raw, targets)| {').replace('                            route_slots.push(slot);\n','')
p.write_text(s)
p=src/'query/position.rs'
s=p.read_text().replace('        if let Some(group) = self.joint_fold() {','''        let folded = self.joint_fold().or_else(|| match goal {
            Goal::Witness => None,
            _ => self.remapped(),
        });
        if let Some(group) = folded {''',1).replace('                && group.raw_words.is_empty()\n','')
a,b=s.index('        let mut size = if group.raw_words.is_empty()'),s.index('        let mut tail = text;')
s=s[:a]+'''        let mut prefix = witness && text.len() >= 2 * PREFIX;
        let mut size = PREFIX;
'''+s[b:]
p.write_text(s)
p=src.parent/'tests/unit/compiler/input.rs'
s=p.read_text().replace('both.compiled.joint_fold().unwrap().raw_words','both.compiled.remapped().unwrap().raw_words')
a,b=orig(p).index('#[test]\nfn joint_fold_rejects_unstable_raw_alternatives_and_vetoes()'),orig(p).index('#[test]\nfn joint_fold_preserves_counts_and_defers_guards_at_witness_cuts()')
p.write_text(s.replace('#[test]\nfn joint_fold_verifies_changed_raw_alternatives_and_vetoes()',orig(p)[a:b]+'#[test]\nfn joint_fold_verifies_changed_raw_alternatives_and_vetoes()'))
