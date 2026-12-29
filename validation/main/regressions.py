"""Direction across builds. Only disjoint panels completed in all compared builds."""
from collections import defaultdict
from math import expm1
from statistics import mean
import sys
from check import changes,emit,n
from summary import panels,root,read
vs=sys.argv[1:] if __name__=='__main__' else []
vs=vs or ['combined','proofs','release']
track=defaultdict(list)
picks=['mixed expressions','mixed western','ordinary','extra languages','case variety','unseen words']
print('builds',' '.join(vs))
seen=set()
for g in picks:
    for p in panels[g].split():
        if not all((root/'results'/f'{p}-{v}.txt').exists() for v in vs):
            print('not all measured',p)
            continue
        rows=[read(p,v) for v in vs]
        keys=sorted(rows[0][0])
        for k in keys:
            uid=(p.startswith("unseen"),k)
            assert uid not in seen,k
            seen.add(uid)
            xy=[a[k] for a,b,d in rows]
            directions=tuple(n.direction(a[k],d) for a,b,d in rows)
            track[p].append((k,xy,directions,rows[0][-1]))
print('panel                         all   up  down  flip other')
for p,lines in sorted(track.items()):
    stable=[sum(all(i==target for i in v) for k,x,v,d in lines) for target in (1,-1)]
    flips=sum(1 in v and -1 in v for k,x,v,d in lines)
    print(f'{p:26}',*(f'{i:5}' for i in (len(lines),*stable,flips,len(lines)-sum(stable)-flips)))
print('All positive flags by cell. CPU,wall in percent for each build')
for p,lines in sorted(track.items()):
    for k,x,v,d in lines:
        if min(v)==1:
            print(p,k,*['{:+.1f},{:+.1f}'.format(*(100*expm1(a) for a in changes(sample))) for sample in x])
print('Same fixtures in each build')
for v,i in zip(vs,range(len(vs))):
    for m in ('expr','words'):
        for batch in (False,True):
            t=[(k,x[i],d) for p,lines in track.items() if (m=='words')==p.startswith('unseen') for k,x,y,d in lines if k.split('/')[-1].startswith('batch_')==batch]
            if t:emit(v+' '+m+(' batch' if batch else ' single'),t)
