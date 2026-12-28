from pathlib import Path
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text()
a=s.index('            let transform =\n',s.index('fn scan_folded('))
b=s.index('            scratch.positions.clear();',a)
p.write_text(s[:a]+'''            let view = group.pipeline.projected_with(input, &mut scratch.projection);
'''+s[b:])
