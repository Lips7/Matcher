"""Rank all primary adverse cells by their share of same-run per-unit CPU."""
from pathlib import Path
import math,statistics as st
import native_report as n
import csv
from collections import defaultdict
root=Path(__file__).resolve().parent
rows=defaultdict(dict)
for r in csv.DictReader((root/'costs/weights.tsv').open(),delimiter='\t'):
    rows[r['panel']][r['cell']]=int(r['units'])
out=[[],[]]
for panel,keep in sorted(rows.items()):
    plans={}
    run=root/'cumulative/runs'
    noise=n.drift(n.read(run/(panel+'-aa.tsv'),plan=plans))
    clocks={}
    data=n.read(run/(panel+'-source12.tsv'),plan=plans,baselines=clocks)
    for cell,units in sorted(keep.items()):
        pairs=data[cell]
        c,w=map(math.expm1,map(st.median,zip(*pairs)))
        assert clocks[cell][0]==units
        baseline=clocks[cell][1][0]/units
        out[cell.split('/')[-1].startswith('batch_')].append((c*baseline,baseline,cell,c,w,n.direction(pairs,noise),all(p[0]>noise[0] for p in pairs)))
for name,mode in zip(('single','batch'),out):
    assert len(mode)==1548
    price=math.fsum(b for a,b,*_ in mode)
    for scope,ok in [('all-higher',lambda r:r[3]>0),('CPU',lambda r:r[6]),('CPU-Wall',lambda r:r[5]==1)]:
        group=[r for r in sorted(mode,reverse=True) if ok(r)]
        print(name,scope,len(group),'gross higher cost',f'{sum(r[0] for r in group)/price:.3%}')
        if scope=='all-higher':continue
        for d,b,k,c,w,*_ in group:print(k,f'{c:+.2%}',f'{w:+.2%}',f'{d/price:+.4%}')
