"""Record the exact external files used for the reproducible offline replay."""
from routes import roots,root,scratch,base
from pathlib import Path
from hashlib import sha256
import os
paths={base/'matcher_rs/process_map/NORMALIZE.txt',root.parent/'structure/rows.tsv',root.parent/'evidence/active.tsv',root.parents[1]/'tenth/general-count.py',Path('/workspace/Matcher/scripts/perf/native_report.py')}
for tag,directory in roots.items():
    path=scratch/directory/'external'
    paths.add(path/'index.tsv')
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,_,_=line.split('\t')
        if kind=='mixed' or tag=='held':
            for ext in ['rules','docs']:paths.add(path/f'{name}.{ext}')
for line in (root/'saved-panels.tsv').read_text().splitlines():
    v,panel=line.split('\t')
    sample=root.parent/('wider' if v in ('stream11','labels11') else 'probe')/'runs'
    for variant in ('aa',v):
        for ext in ('tsv','done'):paths.add(sample/f'{panel}-{variant}.{ext}')
for p in sorted(paths):
    print(sha256(p.read_bytes()).hexdigest(),os.path.relpath(p,root),sep='  ')
