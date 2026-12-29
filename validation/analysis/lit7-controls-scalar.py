#!/usr/bin/env python3
"""Check the scalar admission lower bound on a wider raw dictionary sample."""
from collections import Counter, defaultdict
from pathlib import Path
import os, runpy
m=runpy.run_path('lit7-controls.py')
h3,h4,anchors,buckets,varied=[m[k] for k in ['h3','h4','anchors','buckets','varied']]
def inspect(name,words):
    entries=anchors(words)
    size=sum(map(len,words))
    budget=size//8
    static=[]
    for h in [h3,h4]:
        rows,bits,cost=buckets(entries,h)
        minimum=sum(len(a)*(len(a)-1) for a in rows.values())
        assert cost>=minimum
        static.extend((minimum,cost))
    long=sum(len(w)>8 for w in words)
    terminal=sum(offset==0 for w,offset,x in entries)
    tail=sum(offset+4==len(w) for w,offset,x in entries)
    print('shape',name,len(words),size,budget,long,terminal,tail,*static)
    return (static[1]<=budget,static[3]<=budget,static[0]<=budget)
print('shape name count bytes budget long(>8) head(offset0) tail three-byte-min three-byte-checks all-four-min all-four-checks')
inspect('decisions/covered',sorted([b'card',b'payment',b'declined']+[f'token{i:04}'.encode() for i in range(508)]))
for suite in ['varied','varied-holdout']:
    for script in ['ascii','mixed']:
        words=sorted(w.encode() for w in varied(suite,script,2048)[0])
        if any(w.isascii() for w in words):inspect(suite+'/'+script,words)
D=Path(os.environ.get('SCRATCH','/workspace/scratch'))
sources=['ongoing/sixth/shift/data','continuum/main/vocab','continuum/main/unseen/data','flow/data','flow/confirm-log/work/data','horizon/hold/data']
seen=set()
summary=Counter()
for src in sources:
    base=D/src/'external'
    for line in (base/'index.tsv').read_text().splitlines():
        name,scope,nd,nw=line.split('\t')
        if scope!='literal' or not 193<=int(nw)<=65535:continue
        words=tuple(sorted((base/(name+'.rules')).read_bytes().splitlines()))
        if words in seen:continue
        seen.add(words)
        if len(set(words))!=len(words):
            summary['duplicates']+=1
        elif not any(w.isascii() for w in words):
            summary['no ASCII']+=1
        elif min(map(len,words))<4 or max(map(len,words))>64:
            summary['length']+=1
        elif len({w[0] for w in words})<=3:
            summary['too few initials']+=1
        else:
            summary[str(inspect(src+'/'+name,words))]+=1
print('Wider raw dictionary opportunities',len(seen),'counts by oldOK,newOK,trigramLowerBoundOK',summary)
