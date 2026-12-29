"""Match first-pass regressions against independently calibrated repeats."""
from check import changes, load, n
from summarize import groups, costs
import math,sys

phase="check" if "--direct" in sys.argv else "repeat"
sample="direct" if phase=="check" else "end"
total=selected=again=0
for group in groups.values():
    for g in group.split():
        if g=='real-eval-real-build':
            continue
        cells,d=load(g,sample)
        total+=len(cells)
        higher={k for k,p in cells.items() if n.direction(p,d)>0}
        if not higher:
            continue
        r=g+'-'+phase
        checks,noise=load(r,sample)
        assert higher<=checks.keys()
        both=sorted(k for k in higher if n.direction(checks[k],noise)>0)
        print(f'{g:24} marked {len(higher):3} reassessed {len(checks):3} repeated {len(both):3}')
        selected+=len(higher)
        again+=len(both)
        c=costs(r)
        for k in both:
            x,w=map(math.expm1,changes(checks[k]))
            a,b,u=c[k]
            print(f'  {k:<55} {x:+7.2%} {w:+7.2%} {a:10.2f} {b:10.2f} ns/unit')
print(f'query cells {total} marked {selected} confirmed {again}')
