from pathlib import Path
p=Path("matcher_rs/src/compiler/mod.rs")
s=p.read_text().replace("    pub presence_only: bool,", """    pub presence_only: bool,
    pub joint_conjunction: bool,""")
p.write_text(s)
p=Path("matcher_rs/src/compiler/group.rs")
s=p.read_text().replace("""            let dictionary = Arc::new(Dictionary {
                rules:""", """            // A single positive settles on arrival. A veto requires the
            // complete input. Only positive conjunctions need cut checks.
            let joint_conjunction = joint
                && rules.iter().any(|&id| {
                    let rule = &rule_meta[id];
                    rule.positive > 1 && !rule.has_negative
                });
            let dictionary = Arc::new(Dictionary {
                joint_conjunction,
                rules:""")
p.write_text(s)
p=Path("matcher_rs/src/query/position.rs")
s=p.read_text().replace("""            if let Some(id) = scratch
                .ids
                .matching_indices(self)
                .find(|&id| !rules[id].has_negative)""","""            if group.joint_conjunction
                && let Some(id) = scratch
                    .ids
                    .matching_indices(self)
                    .find(|&id| !rules[id].has_negative)""")
p.write_text(s)
