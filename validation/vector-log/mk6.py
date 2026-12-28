exec(open(__file__.replace("mk6","mk5")).read().replace("replace('mk5','mk1')","replace('mk6','mk1')"))
edit('compiler/plain.rs','''    pub(crate) fn batch_skip(&self, bytes: &[u8]) -> usize {
        match &self.scan {
            PlainIndex::Small(f) => f.skip(bytes),
            _ => self.windows.as_ref().map_or(0, |w| w.skip(bytes)),
        }
    }''','''    pub(crate) fn batch_filter(&self) -> Option<crate::search::BatchFilter<'_>> {
        use crate::search::BatchFilter;
        match &self.scan {
            PlainIndex::Small(f) => Some(BatchFilter::Small(f)),
            _ => self.windows.as_deref().filter(|w| w.vectorized()).map(BatchFilter::Pairs),
        }
    }''')
edit('query/batch.rs','|bytes| rules.batch_skip(bytes)', '|| rules.batch_filter()',2)
edit('search/mod.rs','''pub(crate) use batch::{BatchAction, BatchDfa};''','''pub(crate) use batch::{BatchAction, BatchDfa, BatchFilter};''')
for path in ['search/window.rs','search/filter.rs']:edit(path,"pub(crate) fn skip","pub(super) fn skip")
edit("search/batch.rs","pub(crate) struct BatchDfa", """pub(crate) enum BatchFilter<'a> {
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

pub(crate) struct BatchDfa""")
edit('search/batch.rs',"""fn prepare_witnesses(dfa: &Dfa, skip: impl Fn(&[u8])->usize,""", """fn prepare_witnesses<'a>(dfa: &Dfa, filter: impl Fn()->Option<BatchFilter<'a>>,""")
edit('search/batch.rs',"""    let probe = dfa.max_pattern_len().max(super::MAX_OVERLAP_PATTERN);
    'row: for (cursor, rest) in cursors.iter_mut().zip(bytes) {""","""    let filter=filter();
    'row: for (cursor, rest) in cursors.iter_mut().zip(bytes) {
        let use_filter = filter.as_ref().filter(|_| rest.len()<MIN_BLOCK_BYTES);
        let probe = dfa.max_pattern_len().max(if use_filter.is_some() {16} else {super::MAX_OVERLAP_PATTERN});""")
edit('search/batch.rs', """        let tail = &tail[skip(tail)..];""","""        let tail = &tail[use_filter.map_or(0, |filter| filter.skip(tail))..];""")
edit('search/batch.rs','fn first<T>',"fn first<'a, T>")
edit('search/batch.rs','skip: impl Fn(&[u8])->usize',"skip: impl Fn()->Option<BatchFilter<'a>>")
edit('search/batch.rs','fn scan<const ORDERED: bool>',"fn scan<'a, const ORDERED: bool>")
edit('search/batch.rs','skip: impl Fn(&[u8]) -> usize',"skip: impl Fn()->Option<BatchFilter<'a>>")
edit('search/batch.rs','texts, |_| 0,','texts, || None,',2)
