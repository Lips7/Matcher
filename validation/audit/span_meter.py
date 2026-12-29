"""Run from the temporary tree after applying the external fixture patch."""
from pathlib import Path
def replace(path,old,new):
    p=Path('matcher_rs',path)
    s=p.read_text()
    assert s.count(old)==1,path
    p.write_text(s.replace(old,new))
with Path('matcher_rs/src/lib.rs').open('a') as f:
    f.write("""
#[allow(missing_docs)]
pub mod span_meter {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static COUNTS:[AtomicU64;5]=[const {AtomicU64::new(0)};5];
    pub fn add(i:usize){ COUNTS[i].fetch_add(1, Relaxed); }
    pub fn read()->[u64;5]{std::array::from_fn(|i|COUNTS[i].swap(0, Relaxed))}
}
""")
replace('benches/suite.rs','| "varied-holdout"\n            )','| "varied-holdout" | "external"\n            )')
query='assert_eq!(trace_unit(run), expected);'
replace('benches/suite/runner.rs',query,
    'matcher_rs::span_meter::read(); '+query+'''
            eprint!("{suite}\\t{case}\\t{query}\\t{docs}\\t{proof:016x}");
            for value in matcher_rs::span_meter::read() { eprint!("\\t{value}"); }
            eprintln!();''')
needle='pub(crate) fn original(&self, range: Range<usize>) -> Range<usize> {'
replace('src/views/projection.rs',needle,needle+'''
        assert!(range.start < range.end);
        crate::span_meter::add(0);''')
needle='let last = self.spans.partition_point(|span| span.view_end < range.end);'
replace('src/views/projection.rs',needle,needle+'''
        assert!(first<=last && last<self.spans.len());
        assert_eq!(self.spans[first].view_end>=range.end, first==last);
        crate::span_meter::add(1);
        if first==last {
            crate::span_meter::add(if self.spans[first].copied {2} else {3});
        } else if first+1==last {
            crate::span_meter::add(4);
        }''')
print('suite','case','api','units','proof','all','mapped','same_copied','same_edit','next_span',sep='\t')
