from pathlib import Path
p=Path('matcher_rs/src/search/filter.rs')
s=p.read_text().replace('''            ControlFlow::Continue((start, _)) => self.index.plain_any''','''            ControlFlow::Continue((_, 0)) => None,
            ControlFlow::Continue((start, _)) => self.index.plain_any''').replace('''            ControlFlow::Continue((base, _)) => self''','''            ControlFlow::Continue((_, 0)) => None,
            ControlFlow::Continue((base, _)) => self''').replace('''            ControlFlow::Break(Ok(pos)) | ControlFlow::Continue(pos) => pos,''','''            // The final vector covers every three-byte start. Only an
            // early stop or a row too short for one vector needs the DFA.
            ControlFlow::Continue(pos) if pos != 0 => return ControlFlow::Continue((bytes.len(), 0)),
            ControlFlow::Break(Ok(pos)) | ControlFlow::Continue(pos) => pos,''')
p.write_text(s)
