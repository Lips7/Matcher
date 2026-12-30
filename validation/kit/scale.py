"""Stress the compiler's decisions on small and shared expression sets."""
from pathlib import Path
from random import Random
import sys
src=Path(sys.argv[1])/'external';out=Path(sys.argv[2])
dst=out/'scale/data/external';dst.mkdir(parents=True,exist_ok=True)
rows=[];jobs={k:[] for k in ['scale-find','scale-others']}
for row in (src/'index.tsv').read_text().splitlines():
    original,_,n,_=row.split()
    lang,length,family=original.split('-')
    if family!='pairs' or length=='5120':continue
    pairs=[line.split('&') for line in (src/(original+'.rules')).read_text().splitlines()]
    for size,variant in [(8,'small'),(48,'moderate'),(128,'popular'),(128,'distributed')]:
        rules=[]
        for i,(x,y) in enumerate(pairs[:size]):
            if variant=='distributed':
                x,y=pairs[-1-i]
            if variant=='popular':
                x=pairs[i%2][0]
            rules.append((x+'&'+y,x+'~'+y)[(i//2)%2])
        case=f'{lang}-{length}-{variant}'
        (dst/(case+'.rules')).write_text('\n'.join(rules)+'\n')
        (dst/(case+'.docs')).write_bytes((src/(original+'.docs')).read_bytes())
        rows.append(f'{case}\tmixed\t{n}\t{len(rules)}')
        jobs['scale-find'].append(f'external/{case}/find')
        for api in ['is_match','match_ids_into','find_all_into']:
            jobs['scale-others'].append(f'external/{case}/{api}')
(dst/'index.tsv').write_text('\n'.join(rows)+'\n')
for label,lines in jobs.items():
    Random(51032).shuffle(lines)
    (out/'plans'/(label+'.txt')).write_text('\n'.join(lines)+'\n')
    print(label,len(lines))
