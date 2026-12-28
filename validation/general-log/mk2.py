from pathlib import Path
p = Path('matcher_rs/src/compiler/mod.rs')
s=p.read_text().replace('pub(crate) struct Evidence {','''#[derive(Clone,Copy,PartialEq,Eq)]
pub(crate) enum Scope { Raw, Compact, Transformed }

pub(crate) struct Evidence {''').replace('pub allows_gap: bool,','pub scope: Scope,')
p.write_text(s)
p = Path('matcher_rs/src/compiler/group.rs')
s=p.read_text().replace('''allows_gap: rule_meta[rules[segment.local_rule.0]]
                            .transform
                            .contains(Transform::DELETE),''','''scope: match rule_meta[rules[segment.local_rule.0]].transform {
                            Transform::NONE => super::Scope::Raw,
                            p if p.contains(Transform::DELETE) => super::Scope::Compact,
                            _ => super::Scope::Transformed,
                        },''')
p.write_text(s)
p = Path('matcher_rs/src/compiler/input.rs')
s=p.read_text().replace('    join_check: Option<u16>,','''    join_check: Option<u16>,
    joint_fold: bool,''').replace('''            join_check: joined_check(&merged, source),''','''            joint_fold: bits == Transform::NORMALIZE.bits()
                && !merged.literal_only()
                && rules.iter().zip(parsed).all(|(r, terms)| {
                    r.transform == Transform::NORMALIZE ||
                    (r.transform == Transform::NONE && terms.iter().flat_map(|s|s.alternatives.iter())
                        .all(|t| !crate::views::may_change(&t.literal, Transform::NORMALIZE.bits())))
                }),
            join_check: joined_check(&merged, source),''').replace('''    #[inline]
    pub(crate) fn joined_index''','''    #[inline]
    pub(crate) fn joint_fold(&self) -> Option<&Group> {
        let InputPlan::Identity(views) = &self.input else {return None;};
        views.joint_fold.then_some(&views.merged)
    }

    #[inline]
    pub(crate) fn joined_index''')
p.write_text(s)
p = Path('matcher_rs/src/query/position.rs')
s=p.read_text().replace('compiler::{Compiled, Group}', 'compiler::{Compiled, Group, Scope}').replace('!gap || t.allows_gap','!gap || t.scope == Scope::Compact').replace('''        if matches!(goal, Goal::Witness) {''','''        if let Some(group) = self.joint_fold() {
            return self.scan_folded(group,text,scratch,goal);
        }
        if matches!(goal, Goal::Witness) {''',1).replace('''    #[inline(never)]
    fn joined_views''','''    // A raw subscriber's terms contain no scalar changed by normalization.
    // Every raw hit is therefore present in the transformed index. Verify its
    // bytes and any boundaries in the source before accepting it there.
    #[inline(never)]
    fn scan_folded(&self, group: &Group, text: &str, scratch: &mut Scratch, goal: Goal) -> ControlFlow<usize,bool> {
        use crate::syntax::{boundary, UNCONDITIONAL};
        let view = Transform::NORMALIZE.projected_with(text, &mut scratch.projection);
        let positions = matches!(goal, Goal::First | Goal::Positions);
        let witness = matches!(goal, Goal::Witness);
        scratch.positions.clear();
        scratch.begin_terms(0);
        let found = group.index.evidence(&view.text, witness, |pattern, span| {
            let source = view.original(span.clone());
            for target in &*group.targets[pattern] {
                let (haystack, range) = if target.scope == Scope::Raw {
                    if text[source.clone()] != view.text[span.clone()] { continue; }
                    (text,&source)
                } else {
                    (&*view.text,&span)
                };
                if target.guard != UNCONDITIONAL && target.guard & boundary::class(haystack, range) == 0 { continue; }
                if positions {
                    if target.threshold == 1 {
                        scratch.ranges.entry_or_default(target.fact).add((source.start,source.end),source.end);
                    } else {
                        scratch.positions.entry_or_default(target.fact).record((source.start,source.end),target.threshold);
                    }
                } else if target.threshold == 1 || scratch.count(target.fact, target.threshold) {
                    scratch.ids.notify(self,target.fact,witness)?;
                }
            }
            ControlFlow::Continue(())
        });
        view.recycle(&mut scratch.projection);
        found?;
        for (fact, proof) in scratch.positions.drain() {
            if let Some(end) = proof.required_end() {
                let anchor = (proof.first.0, proof.first.1.max(end));
                scratch.ranges.entry_or_default(fact).add(anchor,end);
            }
        }
        ControlFlow::Continue(true)
    }

    #[inline(never)]
    fn joined_views''')
p.write_text(s)
