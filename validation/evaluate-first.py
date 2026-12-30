"""Use the frozen cost reference and real route counters. Never infer exposure from input shape."""
import sys, math, csv, statistics as stats
from pathlib import Path
from collections import defaultdict
import native_report as n
here=Path(__file__).resolve().parent
def read(p):
    with (here/p).open() as f:yield from csv.DictReader(f,delimiter='\t')
cost={(r['panel'],r['cell']):r for r in read('costs/weights.tsv')}
suites={r['name']:r for r in read('frontier/model.tsv')}
routes={r['name']:r for r in read('frontier/actual-7859a5c6.tsv') if r['worker']=='watch19'}
assert suites.keys()==routes.keys() and len(routes)==461
rows=defaultdict(list)
seen=set()
for plan in sorted((here/'earliest/plans').glob('*.txt')):
    panel=plan.stem
    a,b=[here/'earliest/runs'/f'{panel}-{role}.tsv' for role in ('aa','watch26')]
    if '--partial' in sys.argv and not b.with_suffix('.done').exists():continue
    layout={};ref={}
    aa=n.read(a,plan=layout,cpu_weights=ref)
    noise=n.drift(aa)
    ab=n.read(b,plan=layout)
    assert aa.keys()==ab.keys()==set(plan.read_text().splitlines())
    for key,pairs in ab.items():
        if (panel,key) not in cost:continue
        _,name,op=key.split('/')
        assert op in ('find','batch_find') and key not in seen
        seen.add(key)
        rank=cost[panel,key]
        r=routes[name];suite=suites[name]
        assert int(rank['units'])==ref[key][0]==int(r['all_docs'])
        mode='single' if op=='find' else 'batch'
        active=int(r['active' if op=='find' else 'batch_active'])
        cuts=int(r['cut' if op=='find' else 'batch_cut'])
        assert cuts<=active
        route='cut' if cuts else ('entered' if active else 'inactive')
        band=suite['width']
        cpu,wall=map(stats.median,zip(*pairs))
        row=(float(rank['ns']),math.expm1(cpu),math.expm1(wall),*(math.expm1(c) for c,w in pairs),math.expm1(stats.median(c for c,w in aa[key])),n.direction(pairs,noise))
        for label in ('all',route,band,band+'/'+route,'family/'+suite['family'],'source/'+name.split('-')[0]):rows[mode,label].append(row)
print('mode group cells share cpu wall forward reverse aa contribution lower higher')
for (mode,label),group in sorted(rows.items()):
    denom=sum(r[0] for r in rows[mode,'all'])
    total=sum(r[0] for r in group)
    vals=[sum(r[0]*r[i] for r in group)/total for i in range(1,6)]
    print(mode,label,len(group),*(f'{x:+.2%}' for x in [total/denom,*vals,vals[0]*total/denom]),*(sum(r[-1]==d for r in group) for d in (-1,1)))
if '--partial' not in sys.argv:assert len(seen)==774
