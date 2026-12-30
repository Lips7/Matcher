"""Static boundary and counterexample checks for the shared report array, no matcher."""
from shared import check,Machine
from itertools import product
def admissible(words,heads,missing,maxwidth,record):
    cap=min(65535,(2<<20)//record)
    return max(words,heads)<=cap and heads+missing<=cap and maxwidth<=65535
for record in (32,40):
    cap=min(65535,(2<<20)//record)
    assert admissible(cap,cap,0,65535,record)
    assert not admissible(cap,cap,1,65535,record)
    assert not admissible(cap+1,cap,0,65535,record)
    assert not admissible(1,cap+1,0,1,record)
    assert not admissible(1,1,0,65536,record)
    print('bytes_cap',record,cap,cap*record)
# Alias carries a source spelling that can never be conflated with its folded key.
# Multiple counts and guards belong to the same row, including a wide row fallback.
groups={
    'a':{'A':[(1,True,2,0)],'a':[(2,False,1,3),(3,True,1,0),(4,False,3,0)]},
    'aa':{'aa':[(5,True,2,0),(6,False,1,0)]},
    'baa':{'baa':[(7,False,1,0)]},
    'aaab':{'aaab':[(8,True,1,0)]},
    'ss':{'ß':[(9,True,1,0)],'ss':[(10,False,1,0)]},
    's':{'s':[(11,False,2,3)]},
    '猫a':{'猫a':[(12,True,1,0)]},
}
m=Machine(groups)
size=check(m)
trials=hits=0
for n in range(6):
    for s in product(['a','b','s','猫'],repeat=n):
        text=''.join(s).encode()
        node=0; seen=[]
        for end,b in enumerate(text,1):
            while node and b not in m.edges[node]:node=m.fail[node]
            node=m.edges[node].get(b,0)
            seen.extend((end,end-len(m.keys[p]),p) for p in m.ends[node])
        ref=sorted((end,end-len(key),p) for p,key in enumerate(m.keys) for end in range(1,len(text)+1) if text[:end].endswith(key))
        assert seen==ref
        trials+=1;hits+=len(seen)
print('aliases slots heads words docs reports',size,len(m.heads),len(m.entries),trials,hits)
# A fixed-size first target list cannot erase arbitrarily long inherited chains.
# The row count grows linearly. The number of actual callbacks remains quadratic.
for n in [32,64,128,256]:
    depth=Machine({'a'*i:{'a'*i:[(i,False,1,0)]} for i in range(1,n+1)})
    slots=check(depth)
    reports=sum(map(len,depth.ends))
    assert slots==n and reports==n*(n+1)//2
    print('suffix_depth slots reports',n,slots,reports)
