from pathlib import Path
p=Path('matcher_rs/src/query/literals/plain.rs')
s=p.read_text()
s=s[:s.index('        if !PROBED')] + s[s.index('        let text = match self.windows'):]
p.write_text(s)
