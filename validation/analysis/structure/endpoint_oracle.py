"""Property test for fixed-width positional witnesses under monotonic expansion."""
from collections import defaultdict, Counter
import random

def src(edges,item):
    b,e=item
    return edges[b],edges[e-1]+1

def proof(hits,rank):
    if len(hits)<rank:return None
    s,t=min(hits)
    end=sorted(e for _,e in hits)[rank-1]
    return (s,max(t,end)),end

def combine(terms):
    if None in terms:return None
    b,e=min(anchor for anchor,_ in terms)
    return b,max(e,max(end for _,end in terms))

def replay(edges,terms):
    direct=combine([proof([src(edges,h) for h in hits],rank) for hits,rank in terms])
    plans=[];naive=[]
    for hits,rank in terms:
        if len(hits)<rank:return None,None,None
        widths={}
        # Per-width earliest end and one independent threshold end per condition.
        for b,e in sorted(hits,key=lambda t:t[1]):
            widths.setdefault(e-b,e)
        anchor=min(src(edges,(e-w,e)) for w,e in widths.items())
        nth=sorted(e for _,e in hits)[rank-1]
        end=edges[nth-1]+1
        plans.append(((anchor[0],max(anchor[1],end)),end))
        naive.append(proof(hits,rank))
    baseline=combine(naive)
    return direct,combine(plans),src(edges,baseline)

rng=random.Random(0x32351e04)
c=Counter()
for _ in range(12000):
    edges=[i for i in range(rng.randint(2,30)) for _ in range(rng.randint(1,3))]
    n=len(edges)
    terms=[]
    for _ in range(rng.randint(1,4)):
        hits=set()
        for _ in range(rng.randint(1,4)):
            w=rng.randint(1,min(8,n))
            for _ in range(rng.randint(1,4)):
                end=rng.randint(w,n)
                hits.add((end-w,end))
        terms.append((list(hits),rng.randint(1,min(len(hits),3))))
    expected,actual,shortcut=replay(edges,terms)
    assert expected==actual
    c['proofs']+=1
    c['naive_wrong']+=expected!=shortcut
    if all(len({e-b for b,e in h})==1 for h,r in terms):
        c['single_width']+=1
        assert shortcut==expected
        b=min(b for h,_ in terms for b,e in h)
        e=max(sorted(y for x,y in h)[r-1] for h,r in terms)
        assert src(edges,(b,e))==expected
# ßx expands to ssx. 'ssx|s' has a later view start on a second s,
# but either s alone would occur at view start zero too. Use ﬃx
# turning into ffix and 'ffix|i' to force an actual tie only after mapping.
expected,reduced,naive=replay([0,0,0,1],[([(0,4),(2,3)],1)])
assert (expected,reduced,naive)==((0,1),(0,1),(0,2))
print('PASS',dict(c))
print('ﬃx and ffix|i raw byte ranges expected=(0,3) one-map shortcut=(0,4)')
