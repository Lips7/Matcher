from pathlib import Path
q = Path('matcher_rs/src/query')
p = q/'scratch.rs'
s=p.read_text().replace('Compiled, CompiledRule, Group','Compiled, Group')
s=s.replace("pub(super) fn matches<'a>(", "pub(super) fn matching_indices<'a>(").replace("impl Iterator<Item = &'a CompiledRule>", "impl Iterator<Item = usize> + 'a").replace('                Some(rule)\n','                Some(id)\n')
p.write_text(s)
p = q/'evaluate.rs'
p.write_text(p.read_text().replace('scratch.ids.matches(self).next().map(|rule| rule.id())','scratch.ids.matching_indices(self).next().map(|id| rules[id].id())').replace('scratch.ids.matches(self).map(|rule| rule.id())','scratch.ids.matching_indices(self).map(|id| rules[id].id())'))
p=q/'position.rs'
s=p.read_text().replace('            scratch.ids.clear();\n            prefix = false;', '''            // A rule's nominating fact may arrive before its other terms.
            // Recheck completed conjunctions here. A later veto could still
            // invalidate any rule with a negative condition.
            let rules = self.general_rules();
            if let Some(id) = scratch.ids.matching_indices(self).find(|&id| !rules[id].has_negative) {
                return ControlFlow::Break(id);
            }
            scratch.ids.clear();
            prefix = false;''')
p.write_text(s)
