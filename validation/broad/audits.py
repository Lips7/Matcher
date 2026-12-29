"""Verify every saved pair, workload, control schedule and original proof."""
from pathlib import Path
from summary import read,root,n
import sys
from collections import Counter
jobs={}
counts=Counter()
for row in (root/'results/labels').read_text().splitlines():
    cpu,p,v,a,b,ms,blocks,pairs=row.split()
    case=(p,v)
    assert case not in jobs,case
    jobs[case]=cpu,a,b,ms,int(blocks),int(pairs)
assert {p+'-'+v for p,v in jobs}=={f.stem for f in (root/'runs').glob('*.tsv')}
for (p,v),(cpu,a,b,ms,blocks,pairs) in jobs.items():
    plan=(root/'plans'/(p+'.txt')).read_text().splitlines()
    path=root/'runs'/f'{p}-{v}.tsv'
    assert len(plan)==len(set(plan))
    assert sum(1 for _ in path.open())==len(plan)*blocks*pairs*4+1,path
    counts['control' if v=='aa' else 'comparisons']+=len(plan)
    if v=='aa':
        assert a==b
        continue
    assert jobs[p,'aa']==(cpu,a,a,ms,blocks,pairs),(p,v)
    cells,base,noise=read(p,v)
    assert cells.keys()==set(plan),p
    assert all(len(x)==pairs for x in cells.values())
    counts['panels']+=1
print(len(jobs),'TSV files validated')
print(dict(sorted(counts.items())))
