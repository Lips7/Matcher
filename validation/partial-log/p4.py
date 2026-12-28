from pathlib import Path
src=Path('matcher_rs/src/search')
p=src/'window.rs'
s=p.read_text().replace('    max_offset: usize,','    max_offset: usize,\n    triples: bool,')
s=s.replace('            max_offset,','            max_offset,\n            triples: words.iter().any(|word| word.len() == 3),')
s=s.replace('&& bytes.len() >= 16','&& (bytes.len() >= 64 || (bytes.len() >= 35 && !self.candidate(load(bytes))))')
s=s.replace('if pos <= limit && pos + 3 == bytes.len()', 'if self.triples && pos <= limit && pos + 3 == bytes.len()')
p.write_text(s)
p=src/'filter.rs'
p.write_text(p.read_text().replace('text.len() < 16','text.len() < 34'))
