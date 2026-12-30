"""Verify the narrow replay window needed by mapped first matches."""
from itertools import product
from boundary import exact,vocabularies,words
from collections import Counter
def verify(s,ts,c):
    view,lo,hi,_,_=exact(s)
    hits=[]
    for w,i in ts:
        at=view.find(w)
        while at>=0:
            hits.append((at,at+len(w),i))
            at=view.find(w,at+1)
    c['cases']+=1
    if not hits:
        c['miss']+=1
        return
    def project(t):
        a,b,i=t
        return lo[a],hi[b-1],i
    want=min(map(project,hits))
    winner=min(hits)
    a,b,_=winner
    def owner_end(end):
        while end<len(view) and hi[end]==hi[end-1]:end+=1
        return end
    first_end=a+len(view[a:].decode()[0].encode())
    limit=owner_end(b)
    if first_end==owner_end(first_end) and b==limit:
        pred=project(winner)
        c['unique']+=1
    else:
        pred=min(project(t) for t in hits if a<=t[0] and t[1]<=limit)
        c['replay']+=1
    assert want==pred,(s,ts,winner,want,pred)
    c['naive_wrong']+=int(want!=project(winner))
if __name__=='__main__':
    c=Counter()
    for n in range(5):
        for chars in product('abＡßİﬃ猫',repeat=n):
            for vocab in vocabularies:
                verify(''.join(chars),words(vocab),c)
    for k,v in c.items():print(k,v)
