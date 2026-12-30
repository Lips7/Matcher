"""Report both orientations independently. Hold the direct baseline costs fixed."""
from pathlib import Path
import csv,statistics
import native_report as n
base=Path(__file__).resolve().parent
def proof(p):
    records={}
    with p.open() as stream:
        for row in csv.DictReader(stream,delimiter='\t'):
            records.setdefault(row['cell'],[]).append((row['units_per_pass'],row['proof']))
    assert all(len(values)==32 and len(set(values))==1 for values in records.values())
    return {k:v[0] for k,v in records.items()}
rows={}
for plan in sorted((base/'plans').glob('*.txt')):
    keys=set(plan.read_text().splitlines()); assert len(keys)==144
    aa,ab,ba=[base/'runs'/(plan.stem+'-'+v+'.tsv') for v in ('aa','ab','ba')]
    proofs=proof(aa)
    assert keys==set(proofs) and proof(ab)==proofs==proof(ba)
    costs={}
    forward=n.read(ab,baselines=costs)
    reverse=n.read(ba)
    drift=n.drift(n.read(aa))
    for k in keys:
        assert k not in rows
        flip=[(-x,-y) for x,y in reverse[k]]
        rows[k]=(forward[k],flip,costs[k],n.direction(forward[k],drift),n.direction(flip,drift))
assert len(rows)==864
print('mode rule dictionary size query n cpuAB cpuBA unitAB unitBA wallAB wallBA lower-both higher-both')
for batch in (False,True):
 for variant in ('orig','two'):
  for words in ('books','vocab'):
   for width in ('all','short','medium','long'):
    for complete in (True,False):
        def match(k):
            _,case,api=k.split('/')
            v,d,lang,l,size=case.split('-')
            return (v==variant and d==words and (l==width or width=='all') and
                    api.startswith('batch_')==batch and
                    ('match_ids' in api or 'find_all' in api)==complete)
        selected={k:rows[k] for k in sorted(rows) if match(k)}
        assert len(selected)==(54 if width=='all' else 18)
        root={k:r[2] for k,r in selected.items()}
        series=[{k:r[i] for k,r in selected.items()} for i in (0,1)]
        cpu=[];wall=[];unit=[]
        for measurements in series:
            _,_,c,w,*_=n.summarize(measurements,(0,0))
            cpu.append(c);wall.append(w);unit.append(n.cost_mix(measurements,root,replay=False)[0])
        print('batch' if batch else 'single',variant,words,width,'complete' if complete else 'early',len(selected),
              *(f'{x:+.2%}' for x in cpu+unit+wall),
              *(sum(r[3]==r[4]==d for r in selected.values()) for d in (-1,1)))
