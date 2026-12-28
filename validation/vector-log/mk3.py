exec(open(__file__.replace("mk3","mk1")).read())
p=base/"search/batch.rs"; t=p.read_text()
start=t.index('    #[inline(never)]\n    fn try_skip')
end=t.index('    // The first matching',start)
t=t[:start]+t[end:]
t=t.replace('    pub(crate) rules: Option<&\'a crate::compiler::PackedRules>,','    pub(crate) filter: Option<BatchFilter<\'a>>,').replace('rules: None','filter: None')
t=t.replace("pub(crate) struct BatchDfa", """pub(crate) enum BatchFilter<'a> {
    Small(&'a super::Filter),
    Pairs(&'a super::Windows),
}
impl BatchFilter<'_> {
    fn skip(&self, bytes: &[u8]) -> usize {
        match self {
            Self::Small(f) => f.skip(bytes),
            Self::Pairs(w) => w.skip(bytes),
        }
    }
}

pub(crate) struct BatchDfa""",1)
t=t.replace("fn prepare_witnesses(dfa: &Dfa,", "fn prepare_witnesses(dfa: &Dfa, filter: Option<&BatchFilter<'_>>,")
t=t.replace("dfa.max_pattern_len().max(super::MAX_OVERLAP_PATTERN)", "dfa.max_pattern_len().max(if filter.is_some() {16} else {super::MAX_OVERLAP_PATTERN})")
t=t.replace("*rest = dfa.witness_suffix(rest, probe);", """let tail = &rest[probe - (dfa.max_pattern_len() - 1)..];
        let skipped = filter.map_or(0, |filter| filter.skip(tail));
        let tail = &tail[skipped..];
        *rest = if dfa.can_split(tail.len()) { dfa.witness_suffix(tail, 0) } else { tail };""")
start=t.index('                        for i in 0..4 {')
end=t.index('                    }\n                    for (j,',start)
t=t[:start]+"""                        prepare_witnesses(dfa, self.filter.as_ref(), &mut cursors, &mut bytes);
"""+t[end:]
p.write_text(t)
replace('compiler/plain.rs','''        batch.rules = Some(self);''','''        use crate::search::BatchFilter;
        batch.filter = match &self.scan {
            PlainIndex::Small(f) => Some(BatchFilter::Small(f)),
            _ => self.windows.as_deref().filter(|w| w.vectorized()).map(BatchFilter::Pairs),
        };''')
replace('search/mod.rs','''pub(crate) use batch::{BatchAction, BatchDfa};''','''pub(crate) use batch::{BatchAction, BatchDfa, BatchFilter};''')
