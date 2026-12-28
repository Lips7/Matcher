from pathlib import Path
from collections import defaultdict,Counter
from math import log
exec((Path(__file__).parent/'masks3.py').read_text().split('print(\'case')[0])
def test(rules,docs):
    w = list(words(rules))
    wc = Counter()
    for word in rules:
        for i in range(len(word)-3):
            wc[row(word[i:])]+=1;wc[row(word[i+1:])]+=1
    counts = {n:Counter(s[i:i+n] for s in rules for i in range(len(s)+1-n)) for n in range(1,5)}
    rc = defaultdict(Counter)
    totals = Counter()
    for t in docs:
        e=min([x+len(r) for r in rules if (x:=t.find(r))!=-1] or [len(t)])
        for j in range(e-2):
            totals[t[j:j+4]]+=1
            totals[t[j:j+3]]+=1
    scores=Counter()
    for word in sorted(rules):
        cand=defaultdict(list)
        for i in range(max(1,len(word)-3)):
            x=word[i:i+4]
            u,b,c=[sum(counts[n][x[j:j+n]] for j in range(len(x)+1-n)) for n in range(1,4)]
            p,q,r=[prod(counts[n][x[j:j+n]] for j in range(len(x)+1-n)) for n in range(1,4)]
            grams = wc[row(x)] + wc[row(x[1:])]
            for name, key in [('base',0),('first',i),('last',-i),('uni',u),('bi',b),('tri',c),('up',p),('bp',q),('tp',r),('joint',q*p), ('btrim',b*8+u), ('bround',q*16+p), ('best',totals[x]), ('rarer', min(counts[2][x[j:j+2]] for j in range(len(x)-1)) )]:
                cand[name].append((grams*(1+rc[name][row(x)]), key, i,x))
        for name,arr in cand.items():
            _,_,i,x=min(arr)
            rc[name][row(x)]+=1
            scores[name]+=totals[x]
    return scores
summary=Counter()
for s in sources:
    if s.endswith('-frequent'):continue
    sc=test(*src(s))
    print(s,dict(sc))
    for k,v in sc.items():
        summary[k]+=log(v/sc['base'])
print('avg change', {k:round(100*(2.71828**(v/14)-1),2) for k,v in summary.items()})
