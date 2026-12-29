"""Static full-scan exposure model for the held panel in this directory. No Matcher process is started."""
from pathlib import Path
from collections import defaultdict, Counter
from argparse import ArgumentParser
import re
root=Path(__file__).resolve().parent
parser=ArgumentParser(description=__doc__)
parser.add_argument('--repo',type=Path,default=root/'packed')
parser.add_argument('--held',type=Path,default=root/'held'/'data'/'external')
args=parser.parse_args()
mapping=dict(row.split('\t') for row in (args.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
table=str.maketrans(mapping)
clear=bytes(b & 223 for b in range(256))
def hash_slot(head):
    return (((int.from_bytes(head,'little')|0x20202020)*0x9e3779b1)&0xffffffff)>>20
def pairs(a,b,c,d,mul,mask):
    return ((a+mul*b)&mask,(b+mul*c)&mask,(c+mul*a)&mask,(c+mul*d)&mask,
            (d+mul*b)&mask,(d+mul*a)&mask,(b+mul*a)&mask,(c+mul*b)&mask,
            (a+mul*c)&mask,(d+mul*c)&mask,(b+mul*d)&mask,(a+mul*d)&mask)
def build(words,rows,mul):
    filters=[[0]*rows for _ in range(12)]
    loads=[0]*8
    chains=defaultdict(list)
    for word in words:
        head=word[:4]
        chains[hash_slot(head)].append(word)
        indices=pairs(*head.translate(clear),mul,rows-1)
        winner=max((6*sum(bool(t[j] & (1<<i)) for t,j in zip(filters,indices))-loads[i],i)
                   for i in range(8))[1]
        loads[winner]+=1
        for t,j in zip(filters,indices):
            t[j]|=1<<winner
    assert max(map(len,chains.values()))<=16
    return filters,chains
def model(words,docs,rows,mul,lanes,partial):
    filters,chains=build(words,rows,mul)
    counts=Counter(sets=1)
    for raw in docs:
        counts['rows']+=1
        counts['bytes']+=len(raw)
        if len(raw)>=4096 and len(words)>rows*2:
            counts['longDfa']+=1
            counts['longDfaBytes']+=len(raw)
            continue
        counts['possible']+=1
        counts['possibleBytes']+=len(raw)
        counts['noStarts']+=len(raw)<4
        scalar=not partial and len(raw)<lanes+3
        if scalar and len(raw)>=4:
            counts['scalar']+=1
        work=0
        checks=0
        clean=raw.translate(clear)
        for p in range(len(raw)-3):
            if not scalar:
                a,b,c,d=clean[p:p+4]
                flags=filters[0][(a+mul*b)&(rows-1)] & filters[1][(b+mul*c)&(rows-1)]
                if not flags:continue
                for t,i in zip(filters,pairs(a,b,c,d,mul,rows-1)):
                    flags &= t[i]
                    if not flags:break
                if not flags:continue
                if work>6+p//12:
                    counts['fallback']+=1
                    counts['left']+=len(raw)-p
                    break
                work+=1
            counts['probes']+=1
            head=raw[p:p+4]
            for word in chains.get(hash_slot(head),()):
                counts['checks']+=1
                checks+=1
                if scalar:counts['scalarChecks']+=1
                if word[:4]!=head:continue
                n=len(word)
                if p+n>len(raw):continue
                if n>4:
                    counts['last']+=1
                    if word[-4:]!=raw[p+n-4:p+n]:continue
                    if n>8:
                        counts['middle']+=1
                        if word[4:-4]!=raw[p+4:p+n-4]:continue
                counts['hits']+=1
        counts['withCheck']+=checks>0
    return counts
stats=defaultdict(Counter)
for line in (args.held/'index.tsv').read_text().splitlines():
    name,kind,n,m=line.split('\t')
    _,source,band=name.split('-')
    words=sorted({w.replace(r'\b','').encode() for r in (args.held/(name+'.rules')).read_text().splitlines() for w in re.split('[&~]',r)})
    assert len(words)==int(m)
    assert all(w.decode().translate(table).encode()==w for w in words)
    if band=='control64':
        assert min(map(len,words))==3
        continue
    assert all(4<=len(w)<=64 for w in words)
    docs=(args.held/(name+'.docs')).read_text().split('\n')[:int(n)]
    # All terms are stable. Case folding is equivalent to projection here
    # for the byte verifier and filter. No guards or source checks modeled.
    data=[(x.translate(table) if kind=='mixed' else x).encode() for x in docs]
    for backend,rows,mul,lanes,partial in [('VBMI',64,-2,64,True),('NEON',64,13,16,False),('AVX2',32,1,32,False),('SSSE3/Wasm',16,-3,16,False)]:
        if len(words)>rows*(8 if rows==64 else 3):continue
        result=model(words,data,rows,mul,lanes,partial)
        for tag in ('ALL',source,band):
            stats[backend,tag]+=result
fields='sets rows bytes possible possibleBytes longDfa longDfaBytes noStarts scalar probes checks scalarChecks withCheck last middle hits fallback left'.split()
print('backend group',*fields)
for (backend,tag),r in sorted(stats.items()):
    print(backend,tag,*(r[f] for f in fields))
