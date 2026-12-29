"""One baseline query/document per external API cell from existing views11 TSVs."""
from pathlib import Path
from collections import defaultdict
from statistics import median
import csv
here=Path(__file__).resolve().parent
with (here/'coverage.tsv').open() as f: active={r['name']:r for r in csv.DictReader(f,delimiter='\t') if int(r['eligible'])}
values=defaultdict(list)
for root,panels in [('probe','rules-eval natural-other natural-cjk language-s novel-s novel-hold-s'),('exposure','hold-eval confirm-eval fresh-eval')]:
    for panel in panels.split():
        p=here.parents[1]/'eleventh'/root/'runs'/f'{panel}-views11.tsv'
        assert p.with_suffix('.done').is_file()
        with p.open() as f:
            for r in csv.DictReader(f,delimiter='\t'):
                if r['side']!='1' or not r['cell'].startswith('external/'):continue
                _,name,api=r['cell'].split('/')
                if api not in ('is_match','find','match_ids_into','find_all_into'):continue
                width=name.split('-')[1]
                if width in ('short','medium'):values[width,name,api].append(int(r['cpu_ns'])/int(r['passes'])/int(r['units_per_pass']))
cost={k:median(v) for k,v in values.items()}
print('width fixtures sampledGroups activeIsMatchShare activeFirstControlShare activeOverAllAPIs surveyWeighted maxFullFallback')
for w in ('short','medium'):
    names={n for b,n,a in values if b==w}
    alive=names&active.keys()
    assert len(names)==129,(w,len(names))
    def total(names,api):return sum(cost[w,n,api] for n in names)
    epoch=sum(v for (b,n,a),v in cost.items() if b==w)
    sample=lambda k:sum(cost[w,n,'is_match']*int(active[n][k])/int(active[n]['rows']) for n in alive)
    print(w,len(names),len(alive),f"{total(alive,'is_match')/total(names,'is_match'):.2%}",f"{total(alive,'find')/total(names,'find'):.2%}",f"{total(alive,'is_match')/epoch:.2%}",f"{sample('proof')/total(names,'is_match'):.2%}",f"{sample('fallback')/total(names,'is_match'):.2%}")
