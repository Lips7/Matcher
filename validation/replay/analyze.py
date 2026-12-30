"""Paired cost ratios, estimated separately for the forward and reversed assignments."""
from pathlib import Path
import csv
from collections import defaultdict,Counter
import native_report as n
root=Path(__file__).resolve().parent
def read(file):
    with file.open() as f:yield from csv.DictReader(f,delimiter='\t')
index={r['cell']:r for name in ['expected.tsv','held.tsv'] for r in read(root/name)}
admit={r['fixture'] for r in read(root/'exposure.tsv')}
assert len(index)==464 and len(admit)==27
bins=defaultdict(dict)
seen=set()
cost={}
for f in sorted((root/'plans').glob('*.txt')):
    plan={}
    active=set(f.read_text().splitlines())
    assert not seen.intersection(active)
    seen.update(active)
    for mode in ('00','01','10'):
        p=root/'runs'/f'{f.stem}-{mode}.tsv'
        ctrl={}
        data=n.read(p,plan=plan,cpu_weights=ctrl)
        count=Counter()
        for r in read(p):
            k=r['cell']
            ref=index[k]
            assert ref['panel']==f.stem and r['proof']==ref['proof'] and r['units_per_pass']==ref.get('units',ref.get('units_per_pass'))
            count[k]+=1
        assert data.keys()==active==count.keys() and set(count.values())=={32}
        if mode=='00':
            noise=n.drift(data)
            for k,(units,t) in ctrl.items():
                ns=float(index[k].get('ns',t/units))
                cost[k]=(1,(ns,ns))
        for k,x in data.items():
            _,fixture,api=k.split('/')
            op=api.removeprefix('batch_').removesuffix('_into')
            scope='batch' if api.startswith('batch_') else 'single'
            a,b,c=fixture.split('-')
            if a=='held':
                source='other'
                ok=c!='tail34'
                tags=['all',b,c]
            else:
                source='original'
                ok=fixture in admit
                tags=['all',a,b,fixture]
            path='complete' if op in ('match_ids','find_all') else 'early'
            status=path if ok else 'size'
            if mode=='10':x=[(-a,-b) for a,b in x]
            for t in tags:
                bins[mode,source,status,scope,t][k]=(x,n.direction(x,noise))
assert seen==index.keys()
print('order origin path mode stratum n CPU wall fixed_CPU fixed_wall down up')
for key,group in sorted(bins.items()):
    z={k:x[0] for k,x in group.items()}
    a,b=n.summarize(z,(0,0))[2:4]
    c,d=n.cost_mix(z,cost,replay=False)[:2]
    print(*key,len(z),*(f'{v:+.2%}' for v in (a,b,c,d)),*(sum(x[1]==j for x in group.values()) for j in (-1,1)))
