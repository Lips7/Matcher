from pathlib import Path
src=Path('matcher_rs/src/compiler')
p=src/'plan.rs'
s=p.read_text().replace('source: &super::RuleInput<\'_>, fanout: usize','source: &super::RuleInput<\'_>, fanout: usize, group: &Group')
s=s.replace('    if fanout >= super::SHARED_FACT_FANOUT {', '''    // Identical conditions share a single fact within a scope.
    // Only the surviving subscribers cost work per occurrence.
    if fanout >= super::SHARED_FACT_FANOUT && group.targets.iter().any(|row| row.len() >= super::SHARED_FACT_FANOUT) {''')
p.write_text(s)
p=src/'mod.rs'
s=p.read_text().replace('plan::prefer_joint(&source, layout.max_fanout())','plan::prefer_joint(&source, layout.max_fanout(), &group)')
p.write_text(s)
