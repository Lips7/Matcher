from pathlib import Path
import runpy
runpy.run_path(str(Path(__file__).with_name('c3.py')))
p=Path('matcher_rs/src/search/dense.rs')
s=p.read_text()
s=s.replace('''                self.scan_contiguous(&bytes[..pos], start, &mut cursor, &mut visit)?;
                if self.common_candidates(rest) {''','''                cursor = self.scan_contiguous(&bytes[..pos], start, &mut visit)?;
                if self.common_candidates(rest) {
                    if cursor.state == 0 {
                        return self.ordered(bytes, pos, &mut visit);
                    }''')
s=s.replace('''        self.scan_contiguous(bytes, start, &mut self.cursor(), &mut visit)
    }''','''        self.scan_contiguous(bytes, start, &mut visit)?;
        ControlFlow::Continue(())
    }''')
s=s.replace('''        cursor: &mut Cursor<'_, GENERAL>,
        visit: &mut impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        let mut pos = start;
        let (blocks, tail)''','''        visit: &mut impl FnMut(State, usize) -> ControlFlow<B>,
    ) -> ControlFlow<B, Cursor<'_, GENERAL>> {
        let mut cursor = self.cursor();
        let mut pos = start;
        let (blocks, tail)''')
s=s.replace('''        ControlFlow::Continue(())
    }

    // Probe once per input''','''        ControlFlow::Continue(cursor)
    }

    // Probe once per input''')
p.write_text(s)
