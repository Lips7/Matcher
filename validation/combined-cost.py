"""Cross-contract regression check for the final build using fixed external costs."""
import math,csv,statistics as st,sys
from pathlib import Path
from collections import defaultdict
import native_report as n
root=Path(__file__).resolve().parent
def read(f):
    with f.open() as h:yield from csv.DictReader(h,delimiter='\t')
weights=defaultdict(dict)
for r in read(root/'costs/weights.tsv'):
    weights[r['panel']][r['cell']]=r
data=defaultdict(list)
seen=set()
for panel,items in weights.items():
    path=root/'combined/runs'
    a=path/(panel+'-aa.tsv');b=path/(panel+'-joint26.tsv')
    if '--partial' in sys.argv and not b.with_suffix('.done').exists():continue
    sched={}
    aa=n.read(a,plan=sched)
    ab=n.read(b,plan=sched)
    noise=n.drift(aa)
    for row in read(b):
        if row['cell'] not in items:
            assert panel.endswith('-eval') and '/batch_' in row['cell'];continue
        r=items[row['cell']]
        assert all(row[k]==r[w] for k,w in [('units_per_pass','units'),('proof','proof'),('cpu','cpu')])
    for key,r in items.items():
        assert key not in seen;seen.add(key)
        _,name,api=key.split('/')
        mode='batch' if api.startswith('batch_') else 'single'
        op=api.removeprefix('batch_').removesuffix('_into')
        width=name.split('-')[1]
        group='other' if 'case' not in name else 'case'
        vals=[st.median(pair[i] for pair in ab[key]) for i in (0,1)]
        vals.extend([p[0] for p in ab[key]])
        vals.append(st.median(pair[0] for pair in aa[key]))
        for tag in set(['all',width,op,op+'/'+width,group,group+'/'+op,'controls' if op!='find' else 'find']):
            data[mode,tag].append((float(r['ns']),[math.expm1(v) for v in vals],n.direction(ab[key],noise),panel))
if '--partial' not in sys.argv:assert len(seen)==3096
print('mode stratum cells cpu wall order1 order2 aa most_favorable_omission least_favorable_omission lower higher')
for (mode,tag),rows in sorted(data.items()):
    def avg(rows,i):
        return math.fsum(w*v[i] for w,v,_,_ in rows)/math.fsum(w for w,*_ in rows)
    families=set(r[-1] for r in rows)
    omitted=[avg([r for r in rows if r[-1]!=family],0) for family in families] if len(families)>1 else [math.nan]
    print(mode,tag,len(rows),*(f'{q:+.2%}' for q in [*(avg(rows,i) for i in range(5)),min(omitted),max(omitted)]),*(sum(r[2]==d for r in rows) for d in (-1,1)))
