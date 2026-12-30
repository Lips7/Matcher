"""Do not compare between switches. Each has its own 0 control in identical code."""
from pathlib import Path
import native_report as n
import csv,math,statistics as stats
from collections import defaultdict
root=Path(__file__).resolve().parent
expected={r['cell']:r for r in csv.DictReader((root/'weights.tsv').open(),delimiter='\t')}
dictionaries={r['dictionary'] for r in csv.DictReader((root/'dicts.tsv').open(),delimiter='\t')}
assert len(dictionaries)==15
def read(lang,i,plan,keys):
    p=root/'runs'/f'{lang}-{i}.tsv'
    rows=n.read(p,plan=plan)
    assert rows.keys()==keys
    counts=defaultdict(int)
    for r in csv.DictReader(p.open(),delimiter='\t'):
        k=r['cell']; counts[k]+=1
        assert expected[k]['proof']==r['proof'] and expected[k]['units']==r['units_per_pass']
    assert counts.keys()==keys and set(counts.values())=={32}
    return rows
groups=defaultdict(dict)
for f in sorted((root/'plans').glob('*.txt')):
    lang=f.stem
    plan={}
    keys=set(f.read_text().splitlines())
    assert len(keys)==72
    drift=n.drift(read(lang,0,plan,keys))
    for i in (1,2):
        for k,x in read(lang,i,plan,keys).items():
            _,name,api=k.split('/')
            _,width,terms=name.split('-')
            mode='batch' if api.startswith('batch') else 'single'
            group='labels' if lang in ('ar','he','hi') else 'prefix'
            cut=width=='long' if group=='labels' else width!='short' and f'{lang}-medium-{terms}' in dictionaries
            called=i==(1 if group=='labels' else 2)
            status='opportunity' if cut and called else 'other-table' if not called else 'inactive'
            for tag in ['all',lang,width,terms[:4]]:
                groups[i,status,mode,tag][k]=(x,n.direction(x,drift))
print('switch group mode tag cells geomean_CPU geomean_wall fixed_CPU fixed_wall lower higher')
for key,table in sorted(groups.items()):
    a={k:v[0] for k,v in table.items()}
    _,_,c,w,*_=n.summarize(a,(0,0))
    def fixed(i):
        def cost(k):return float(expected[k]['ns'])
        return math.fsum(cost(k)*math.expm1(stats.median(r[i] for r in rows)) for k,rows in a.items())/math.fsum(map(cost,a))
    print(*key,len(a),*(f'{x:+.2%}' for x in [c,w,fixed(0),fixed(1)]),*(sum(v[1]==d for v in table.values()) for d in (-1,1)))
