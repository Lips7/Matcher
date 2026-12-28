from pathlib import Path
from subprocess import check_output
import runpy
runpy.run_path(str(Path(__file__).with_name('c4.py')))
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text()
s=s.replace('''    // FIRST callers always break at the first matching state.
    #[inline]
    fn scan<const FIRST: bool, B>(''','''    #[inline]
    fn scan<B>(''').replace('fn scan_ordered<const FIRST: bool, B>(', 'fn scan_ordered<B>(')
s=s.replace('''        start: usize,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,""'''.rstrip('"'),'''        start: usize,
        probe: Prefix,
        mut visit: impl FnMut(State, usize) -> ControlFlow<B>,''')
s=s.replace('''                if FIRST {
                    if let Some((state, end)) = self.probe(&rest[..16]) {
                        return visit(state, start + end);
                    }
                } else {
                    pos += 16;
                    self.scan_contiguous(&bytes[..pos], start, &mut cursor, &mut visit)?;
                }''','''                match probe {
                    Prefix::First => {
                        if let Some((state, end)) = self.probe(&rest[..16]) {
                            return visit(state, start + end);
                        }
                    }
                    Prefix::Evidence => {
                        pos += 16;
                        self.scan_contiguous(&bytes[..pos], start, &mut cursor, &mut visit)?;
                    }
                    Prefix::None => {}
                }''')
s=s.replace('pub(crate) type State = u32;', '''pub(crate) type State = u32;

// A complete scan cannot stop on the prefix. Give potential witnesses
// and first-end queries the chance to settle before sampling farther.
enum Prefix {
    None,
    First,
    Evidence,
}''')
s=s.replace('self.scan::<FIRST, _>(bytes, start, visit)', 'self.scan(bytes, start, probe, visit)').replace('.scan_ordered::<true, _>(bytes, start,', '.scan_ordered(bytes, start, Prefix::First,').replace('.scan::<true, _>(bytes, start,', '.scan(bytes, start, Prefix::First,')
s=s.replace('''        mut fresh: impl FnMut(usize) -> bool,
        mut visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.scan_ordered::<false, _>(bytes, start, |s, end| {''','''        fresh: impl FnMut(usize) -> bool,
        visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.visit(bytes, start, Prefix::None, fresh, visit)
    }

    pub(super) fn evidence<B>(
        &self,
        bytes: &[u8],
        start: usize,
        early: bool,
        visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let probe = if early { Prefix::Evidence } else { Prefix::None };
        self.visit(bytes, start, probe, |_| true, visit)
    }

    #[inline]
    fn visit<B>(
        &self,
        bytes: &[u8],
        start: usize,
        probe: Prefix,
        mut fresh: impl FnMut(usize) -> bool,
        mut visit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        self.scan_ordered(bytes, start, probe, |s, end| {''')
p.write_text(s)
p=Path('matcher_rs/src/search/lanes.rs')
s=check_output(['git','show',f'HEAD:{p}'],text=True)
s=s.replace('return dfa.occurrences(bytes, 0, |_| true, |id, _| hit(id));', 'return dfa.evidence(bytes, 0, early, |id, _| hit(id));')
s=s.replace('''        if !early && let Some(blocks) = self.blocks(text, true) {
            return blocks.visit(hit);
        }
        self.occurrences(text, hit)''','''        if !early && let Some(blocks) = self.blocks(text, true) {
            return blocks.visit(hit);
        }
        if early && let Some((dfa, start)) = self.dense_index() {
            let Some(start) = start.offset(text) else {
                return ControlFlow::Continue(());
            };
            return dfa.evidence(text.as_bytes(), start, true, hit);
        }
        self.occurrences(text, hit)''')
p.write_text(s)
