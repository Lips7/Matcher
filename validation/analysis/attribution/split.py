"""Post hoc estimates. Panel labels are not runtime activation counts."""
from pathlib import Path
from collections import defaultdict
import csv,math,statistics,sys
import native_report as native
here=Path(__file__).resolve().parent
study=here.parent
if study.name=='analysis':study=study.parent
with (here/'dicts.tsv').open() as f:prefix={r['dictionary'] for r in csv.DictReader(f,delimiter='\t')}
with (study/'costs/weights.tsv').open() as f:weights=list(csv.DictReader(f,delimiter='\t'))
rows=defaultdict(dict)
for r in weights:rows[r['panel']][r['cell']]=float(r['ns'])
data=defaultdict(list)
print('CPU/wall both-pair regressions beyond same-panel A/A p90')
for p,table in rows.items():
    path=study/'fusion/runs'
    schedule={}
    base=native.read(path/(p+'-aa.tsv'),plan=schedule)
    trial=native.read(path/(p+'-solid16.tsv'),plan=schedule)
    noise=native.drift(base)
    for k,w in table.items():
        _,text,api=k.split('/')
        lang,width,kind=text.split('-')[:3]
        mode='batch' if api.startswith('batch_') else 'single'
        tag='outside'
        if p.startswith('natural'):
            tag='control'
            if lang in ('ar','he','hi'):tag='labels' if width=='long' and not api.endswith('is_match') else 'below'
            if f'{lang}-medium-{kind}' in prefix:tag='prefix' if width!='short' else 'below'
        goal='complete' if ('find_all' in api or 'match_ids' in api) else 'early'
        cpu,wall=[math.expm1(statistics.median(col)) for col in zip(*trial[k])]
        direction=native.direction(trial[k],noise)
        if direction==1:print(p,k,tag,*(f'{x:+.2%}' for x in [cpu,wall]))
        for scope in (goal,'all'):
            for subset in {tag,'whole','expected' if tag in ('prefix','labels') else 'rest'}:
                data[mode,scope,subset].append((w,cpu,wall,direction))
print('mode scope group n weight fixed_cpu fixed_wall pp_cpu pp_wall lower higher')
for (m,q,g),items in sorted(data.items()):
    total=math.fsum(t[0] for t in data[m,'all','whole'])
    w=math.fsum(t[0] for t in items)
    a,b=(math.fsum(t[0]*t[i] for t in items) for i in [1,2])
    print(m,q,g,len(items),f'{w/total:.2%}',f'{a/w:+.2%}',f'{b/w:+.2%}',f'{a/total*100:+.3f}',f'{b/total*100:+.3f}',*(sum(t[3]==v for t in items) for v in (-1,1)))
