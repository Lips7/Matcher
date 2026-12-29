"""Account for compilation and unequal costs. No deployment frequencies assumed."""
import sys
sys.argv.append('--direct')
from collections import defaultdict
from statistics import mean
from math import exp
from check import load,changes
from summarize import costs,groups


def average(group):
    out=defaultdict(list)
    for k,c in costs(group).items():
        lang,band,_=k.split('/')[1].split('-')
        out[lang,band].append(c)
    return {k:(mean(x[0] for x in v),mean(x[1] for x in v)) for k,v in out.items()}


def payback(build,queries,description):
    assert set(build)==set(queries)
    print(description)
    print('dictionary    build ns (old,new)    query ns (old,new)  amortization in rows')
    for k in sorted(build)+[None]:
        if k is None:
            a,b=map(mean,zip(*build.values()))
            c,d=map(mean,zip(*queries.values()))
        else:
            a,b=build[k]
            c,d=queries[k]
        cost=(b-a)/(c-d) if c>d and b>=a else None
        print(f'{("-".join(k) if k else "aggregate"):<13} {a:10.1f} {b:10.1f} {c:9.1f} {d:9.1f}  {cost if cost is not None else "n/a"}')


def weighted(selectors):
    rows=[]
    for group in selectors.split():
        cells,d=load(group,'direct')
        for k,(a,b,u) in costs(group).items():
            change=exp(changes(cells[k])[0])-1
            rows.append((a,change,u))
    def ratio(e):
        return sum(a*change*u**e for a,change,u in rows)/sum(a*u**e for a,change,u in rows)
    print(f'{selectors:59} {len(rows):4d}  {ratio(0):+7.2%}  {ratio(1):+7.2%}')


if __name__=='__main__':
    for k,label in [('', 'Single'),('-batch','Batch')]:
        payback(average('real-eval-real-build'),average('real-eval-real'+k),label)
    print('Median paired CPU change weighted by baseline CPU per document, then all rows')
    for group in ['core-eval','core-eval-batch','real-eval-real','real-eval-real-batch',
                  'rules-eval','fresh-eval confirm-eval hold-eval','cross-eval',
                  'alt-eval','natural-cjk','natural-cjk-batch','natural-other','natural-other-batch']:
        weighted(group)
