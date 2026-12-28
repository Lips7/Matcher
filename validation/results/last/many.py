from pathlib import Path
p=Path('matcher_rs/src/query/scratch.rs')
s=p.read_text().replace('''    // A rule without vetoes can finish on a fact that was not its
    // nomination. Remember one last missing fact, keeping all nominees
    // for the complete scan if another rule takes its place.
    waiting: Option<(usize, usize)>,''','''    // One positive-only proof per missing fact is enough for a witness.
    // A collision only delays early termination, since the final pass
    // still visits all nominees.
    waiting: [(usize, usize); 32],
    live: u32,''').replace('self.waiting = None;', 'self.live = 0;')
start=s.index('        if witness\n            && let Some((missing')
end=s.index('        if !facts.nominates(fact)',start)
s=s[:start]+'''        let slot = fact % self.waiting.len();
        if witness && self.live & (1 << slot) != 0 {
            let (missing, id) = self.waiting[slot];
            if missing == fact {
                return ControlFlow::Break(id);
            }
        }
'''+s[end:]
s=s.replace('self.waiting = Some((need, id));','''let slot = need % self.waiting.len();
                    self.waiting[slot] = (need,id);
                    self.live |= 1 << slot;''')
p.write_text(s)
