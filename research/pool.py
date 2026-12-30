"""Compare candidates to their common baseline. Equal sources, paired scales and call shape."""
from pathlib import Path
from collections import defaultdict
from statistics import median
import math,sys,csv
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'plain27-hold'))
import report
workers=sys.argv[1:]
def collect(scope):
    grouped=defaultdict(dict)
    for v in workers:
        folder=root/f'{v}-{scope}'
        if not folder.is_dir():continue
        for x in report.load(folder,True):
            assert x['op']=='find'
            cell=x['cell'].replace('-t48-','-r48-').replace('-t256-','-r256-')
            grouped[cell][v]=x
    return {k:g for k,g in grouped.items() if set(g)==set(workers)}
def score(cohort,g,worker):
    return g[worker],median(v['ns'] for v in g.values())
def summarize(cohort,panels):
    groups=defaultdict(list)
    for split,table in panels.items():
        for k,results in table.items():
            for v in workers:
                x,w=score(split,results,v)
                src=x['source']
                for tag in ('all',x['band']):
                    groups[v,x['mode'],x['kind'],tag].append((src,w,x))
    def mean(g,attr='ratio'):
        return math.fsum(w*(x[attr]-1) for _,w,x in g)/math.fsum(w for _,w,x in g)
    for key,g in sorted(groups.items()):
        omit=[mean([r for r in g if r[0]!=s]) for s in set(s for s,_,_ in g) if any(r[0]!=s for r in g)]
        print(cohort,*key,len(g),*(f'{p:+.2%}' for p in [*(mean(g,a) for a in ('ratio','wall','forward','reverse','aa')),max(omit,default=math.nan)]),sum(x['direction']==-1 for _,_,x in g),sum(x['direction']==1 for _,_,x in g))
print('panel worker mode input band n fixed_cpu wall order_a order_b same_exe worst_omit lower higher')
tables={s:collect(s) for s in ('hold','tail','scope')}
for s,t in tables.items():summarize(s,{s:t})
both=tables['hold'].keys() & tables['tail'].keys()
summarize('matched',{s:{k:tables[s][k] for k in sorted(both)} for s in ('hold','tail')})
