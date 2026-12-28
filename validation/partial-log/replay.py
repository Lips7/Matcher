"""Count eligible anchors in the two locally prepared UD short inputs without timing."""
from collections import Counter
from pathlib import Path
import math,re
root=Path("/workspace/scratch/flow")
def value(x):
    return (int.from_bytes(x[:3],"little")*0x9e3779b900)&4294967295
def row(x): return value(x)>>19
def probes(x):
    a,b,c,d=x
    return [(h-3*g)%64 for h,g in [(a,b),(b,c),(c,a),(c,d),(d,b)]]
def grams(s):return [s[i:i+4] for i in range(len(s)-3)]
def build(words):
    freq=Counter(row(v) for w in words for x in grams(w) for v in [x,x[1:]])
    rows=Counter()
    checks=Counter()
    masks=[[0]*64 for i in range(5)]
    for p,w in enumerate(sorted(words)):
        x=min(grams(w),key=lambda x:(freq[row(x)]+freq[row(x[1:])])*(1+rows[row(x)]))
        rows[row(x)]+=1
        checks[(row(x),x[3]&31)]+=1
        for i,k in enumerate(probes(x)):masks[i][k]|=2<<(p%7)
    bucket_work=sum(rows[row(x)] for w in words for x in grams(w) if checks[(row(x),x[3]&31)])
    if bucket_work-len(words)>sum(map(len,words))//8:return None
    cost=sum(math.prod(sum(bool(i&1<<j) for i in m) for m in masks) for j in range(8))/64**5
    def probe(x):
        bits=254
        for i,k in enumerate(probes(x)):bits&=masks[i][k]
        return bool(bits)
    return cost,probe,lambda x: bool(checks[(row(x),x[3]&31)])
print('fixture, literals, density, (rows, under67, empty masks, literal misses, starts, SIMD candidates, p5 chosen, chosen starts, chosen candidates)')
for label in ['frequent','midrank','infrequent']:
    stats=[]
    for p in [root/'data'/'external',root/'confirm-log'/'work'/'data'/'external']:
        for f in sorted(p.glob(f'??-short-{label}.docs')):
            docs=f.read_bytes().splitlines()
            rules=f.with_suffix('.rules').read_bytes().splitlines()
            words=set(w for r in rules for w in re.split(br'[&~]',r.replace(br'\b',b'')))
            result=build(words)
            if not result:
                print(f.stem,"declined by existing bucket work limit")
                continue
            cost,probe,candidate=result
            assert cost<1/48
            short=[x for x in docs if len(x)<67]
            nocand=[x for x in short if not any(map(probe,grams(x)))]
            miss=[x for x in short if not any(w in x for w in words)]
            chosen=[x for x in short if len(x)>=64 or (len(x)>=32 and not candidate(x[:4]))]
            stats.append((len(docs),len(short),len(nocand),len(miss),sum(len(x)-3 for x in short),sum(sum(map(probe,grams(x))) for x in short),len(chosen),sum(len(x)-3 for x in chosen),sum(sum(map(probe,grams(x))) for x in chosen)))
            print(f.stem,len(words),round(cost,3),stats[-1])
    print(label,tuple(map(sum,zip(*stats))))

