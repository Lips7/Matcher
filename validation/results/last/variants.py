import sys
from pathlib import Path
kind=sys.argv[1]
src=Path('matcher_rs/src')
q=src/'query/scratch.rs'
s=q.read_text()
f=src/'compiler/facts.rs'
t=f.read_text()
if kind=='slots':
    s=s.replace('''    // One positive-only proof per missing fact is enough for a witness.
    // A collision only delays early termination, since the final pass
    // still visits all nominees.
    waiting: [(usize, usize); 32],
    live: u32,''','''    // One positive-only proof per missing fact is enough for a witness.
    waiting: Slots<usize>,''').replace('self.live = 0;', 'self.waiting.clear();')
    a=s.index('        let slot = fact %')
    b=s.index('        if !facts.nominates(fact)',a)
    s=s[:a]+'''        if witness && let Some(&id) = self.waiting.get(fact) {
            return ControlFlow::Break(id);
        }
'''+s[b:]
    s=s.replace('''                    let slot = need % self.waiting.len();
                    self.waiting[slot] = (need, id);
                    self.live |= 1 << slot;''','''                    *self.waiting.entry_or_default(need) = id;''')
    assert 'live' not in s[:s.index('pub(super) fn matching_indices')]
elif kind=='mirror':
    t=t.replace('    heads: Vec<usize>,','    heads: Vec<usize>,\n    pub(crate) secondary: Vec<usize>,')
    t=t.replace('''        Facts {
            terms: self.terms,''','''        let mut secondary = Vec::new();
        for (id,r) in rules.iter().enumerate() {
            if r.positive > 1 && !r.has_negative {
                if secondary.is_empty() {
                    secondary.resize(heads.len(),usize::MAX);
                }
                for &fact in &self.terms[r.term_start..][1..r.positive] {
                    secondary[fact] = id;
                }
            }
        }
        Facts {
            terms: self.terms, secondary,''')
    s=s.replace('if !self.proved.mark_growing(fact) || !facts.nominates(fact) {','''if !self.proved.mark_growing(fact) {
            return ControlFlow::Continue(());
        }
        if witness
            && let Some(&id) = facts.secondary.get(fact)
            && id != usize::MAX
            && facts.conditions(compiled.general_rules(), id).iter().all(|&f| self.proved.contains(f)) {
            return ControlFlow::Break(id);
        }
        if !facts.nominates(fact) {''')
else: raise ValueError(kind)
q.write_text(s);f.write_text(t)
