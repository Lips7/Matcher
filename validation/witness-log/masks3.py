from pathlib import Path
from collections import Counter
from math import prod
P = Path(__file__).parent/'data'
sources = ['dev','holdout']+[f'{x}-long-{y}' for x in ['it','de','fr','en','nl','es'] for y in ['midrank','infrequent','frequent']]
def row(x):
    return int.from_bytes(x[:3],'little')*0x3779b900 >> 19 & 8191
def pairs(x):
    a,b,c,d=x if len(x)==4 else x+b'\0'
    return tuple((x-2*y)&63 for x,y in [(a,b),(b,c),(c,a),(c,d),(d,b),(d,a)])
def src(s):
    if s in ['dev','holdout']:
        return sorted((P/'en-128.txt').read_bytes().splitlines()), (P/s/'en-long.txt').read_bytes().splitlines()
    return tuple((P/'external'/f'{s}.{k}').read_bytes().splitlines() for k in ['rules','docs'])
def words(rules):
    wc = Counter()
    for w in rules:
        for i in range(len(w)-3):
            wc[row(w[i:])]+=1;wc[row(w[i+1:])]+=1
    rc=Counter()
    for word in sorted(rules):
        _,offs,x=min([((wc[row(x)] + wc[row(x[1:])])*(1+rc[row(x)]),i,x) for i in range(len(word)-3) for x in [word[i:i+4]]] or [(0,0,word)])
        rc[row(x)]+=1
        yield x,word,offs
def simulate(anchors,mode):
    masks = [[0]*64 for _ in range(6)]
    t = any(len(x)==3 for x,_,_ in anchors) or mode==0
    if t:
        masks[3:]=[[1]*64 for _ in range(3)]
    ds = [[0]*6 for _ in range(8)]
    for i,(x,w,o) in enumerate(anchors):
        a = pairs(x)
        def score(k):
            return prod(d+(masks[h][a[h]]&(1<<k)==0) for h,d in enumerate(ds[k])) - prod(ds[k])
        k = 0 if len(x)==3 else min(range(int(t),8),key=score) if mode==1 else 1+i%7
        for h,p in enumerate(a):
            ds[k][h]+=masks[h][p]&(1<<k)==0
            masks[h][p]|=1<<k
    return masks
print('case avg-end anchors checksOld checksNew old drop pOld pNew')
for s in sources:
    rules,texts=src(s); anchors=list(words(rules)); old=simulate(anchors,0); new=simulate(anchors,1)
    seen={x for x,w,o in anchors}
    c=Counter()
    for t in texts:
        ends=[x+len(r) for r in rules if (x:=t.find(r))!=-1]; end=min(ends or [len(t)])
        c['end']+=end
        for i in range(end-3):
            x=t[i:i+4]
            if x in seen or x[:3] in seen:c['anc']+=1
            a,b,d,e,f,g=pairs(x)
            for n,m in enumerate([old,new]):
                if m[0][a]&m[1][b]&m[2][d]&m[3][e]&m[4][f]&m[5][g]:c[n]+=1
    print(s,*(round(c[r]/len(texts),2) for r in ['end','anc',0,1]), *(round(100*c[r]/c['end'],3) for r in [0,1]))
