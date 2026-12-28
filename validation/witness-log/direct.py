from pathlib import Path
p=Path('matcher_rs/src/query/literals/plain.rs')
s=p.read_text()
s=s[:s.index('            if !PROBED')] + s[s.index('            match w.any(self.patterns(), text)'):]
p.write_text(s)
p=Path('matcher_rs/src/search/window.rs')
s=p.read_text()
s=s[:s.index('    // On a long document')] + s[s.index('    // A witness may be returned'):]
s=s.replace('''            let mut until = 0;
            let scan''','''            // Settle a probable immediate match without the vector setup.
            if bytes.len() >= 64 {
                let x = load(bytes);
                if self.candidate(x) {
                    for entry in self.bucket(x).iter().take(2) {
                        if let Some(hit) = entry.verify(patterns, bytes, 0, x) {
                            return Ok(Some(hit.pattern));
                        }
                    }
                }
            }
            let mut until = 0;
            let scan''')
p.write_text(s)
