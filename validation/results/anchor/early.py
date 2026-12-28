from pathlib import Path
p=Path('matcher_rs/src/query/anchors.rs')
s=p.read_text().replace('''                // A lone positive term has no pending veto or other condition.
                if witness && plan.rule_terms(nominated[0]).len() == 1 {
                    return ControlFlow::Break(group.rule_index(nominated[0]).0);
                }''','''                // The anchor can arrive after every other required term.
                if witness {
                    for &local in nominated {
                        let id = group.rule_index(local).0;
                        let terms = plan.rule_terms(local);
                        if terms.len() == 1 || (!self.general_rules()[id].has_negative
                            && terms[1..].iter().all(|&t| scratch.segments[t].reached(epoch,plan.thresholds[t]))) {
                            return ControlFlow::Break(id);
                        }
                    }
                }''')
p.write_text(s)
