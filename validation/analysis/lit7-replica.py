"""Candidate-cost census only. No matcher execution. Retain original anchor choice."""
from pathlib import Path
from collections import Counter
from functools import cache
D=Path('/workspace/scratch')
def four(w):return [int.from_bytes(w[p:p+4],'little') for p in range(len(w)-3)]
def row(x,n=1):return (x*((0x9e3779b9<<8)//n)&0xffffffff)>>19
def bit(x):return 1<<((x>>24)&31)
@cache
def anchors(ws):
    freq=Counter();load=Counter();entries=[]
    for w in ws:
        for x in four(w):
            freq[row(x)]+=1;freq[row(x>>8)]+=1
    for w in ws:
        tri=len(w)==3
        x=int.from_bytes(w,'little') if tri else min(four(w),key=lambda x:(freq[row(x)]+freq[row(x>>8)])*(1+load[row(x)]))
        load[row(x)]+=1;entries.append((x,tri))
    return entries
@cache
def models(ws):
    sample=[x for w in ws for x in four(w) or [int.from_bytes(w,'little')]]
    out=[]
    for n in (1,4,16):
        heads=Counter();bits=Counter()
        for x,tri in anchors(ws):
            for i in range(n if tri else 1):
                k=row(x+(i<<24),n)
                heads[k]+=1;bits[k]|=0xffffffff if tri else bit(x)
        def checks(xs):return sum(heads[row(x,n)] for x in xs if bits[row(x,n)]&bit(x))
        extra=checks(sample)-len(ws)
        out.append((n,sum(heads.values()),max(heads.values()),extra,extra<=sum(map(len,ws))//8,heads,bits))
    return out
def report(name,ws,docs):
    print(name,len(ws),sum(len(w)==3 for w in ws),len(docs),end=' ')
    xs=[x for d in docs for x in four(d)+([int.from_bytes(d[-3:],'little')] if len(d)>=3 else [])]
    for n,num,cap,ex,admit,heads,bits in models(ws):
        cmps=sum(heads[row(x,n)] for x in xs if bits[row(x,n)]&bit(x))
        print(f'{num}/{cap}/{ex}/{int(admit)}/{cmps}',end=' ')
    print(flush=True)
print('name N triples docs (entries/maxChain/excess/eligible/unfilteredFullScanChecks)*{1,4,16}')
for path in sorted((D/'recover-panel/target/bench-data').glob('en-*.txt')):
    report(path.name,tuple(sorted(path.read_bytes().splitlines())),[])
for folder in ('flow/burst-inputs','horizon/row-recheck/data','horizon/partial-log/data'):
    base=D/folder/'external'; groups={}
    for l in (base/'index.tsv').read_text().splitlines():
        name,k,_,size=l.split('\t')
        if k!='literal' or not 17<=int(size)<=192: continue
        ws=tuple(sorted(set((base/(name+'.rules')).read_bytes().splitlines())))
        if min(map(len,ws))!=3 or max(map(len,ws))>64:continue
        groups.setdefault(ws,(name,[]))[1].extend((base/(name+'.docs')).read_bytes().splitlines())
    for ws,(name,docs) in groups.items():report(name,ws,docs)
