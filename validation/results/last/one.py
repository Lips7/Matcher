from pathlib import Path
p=Path('matcher_rs/src/query/scratch.rs')
s=p.read_text().replace('    nominations: Vec<usize>,','''    nominations: Vec<usize>,
    // A rule without vetoes can finish on a fact that was not its
    // nomination. Remember one last missing fact, keeping all nominees
    // for the complete scan if another rule takes its place.
    waiting: Option<(usize, usize)>,''').replace('self.nominations.clear();','self.nominations.clear();\n        self.waiting = None;')
s=s.replace('if !self.proved.mark_growing(fact) || !facts.nominates(fact) {','''if !self.proved.mark_growing(fact) {
            return ControlFlow::Continue(());
        }
        if witness && let Some((missing, id)) = self.waiting && missing == fact {
            return ControlFlow::Break(id);
        }
        if !facts.nominates(fact) {''')
i=s.index('                if !rule.has_negative')
j=s.index('\n            }\n        }',i)
s=s[:i]+'''                if rule.has_negative {
                    continue;
                }
                if rule.positive == 1 {
                    return ControlFlow::Break(id);
                }
                let mut missing = facts.conditions(rules, id)[1..].iter().copied()
                    .filter(|&f| !self.proved.contains(f));
                let Some(need) = missing.next() else {
                    return ControlFlow::Break(id);
                };
                if missing.next().is_none() {
                    self.waiting = Some((need, id));
                }'''+s[j:]
p.write_text(s)
