from pathlib import Path
p=Path('matcher_rs/src/compiler/plain.rs')
s=p.read_text()
k='        if self.remainder.is_some() || !self.derived.is_empty() {'
assert s.count(k)==1
p.write_text(s.replace(k,'''        // Pair masks can check many independent starts in a single row.
        if self.windows.as_ref().is_some_and(|w| w.vectorized()) {
            return None;
        }
'''+k))
