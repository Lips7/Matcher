#!/usr/bin/env python3
"""Offline candidate census with actual VBMI assignment. No matcher invocation."""
from pathlib import Path
import math,csv,statistics
from collections import Counter,defaultdict
from functools import cache
D=Path('/workspace/scratch')
dirs={'real':'rethink/third/data','ordinary':'flow/data','confirm':'flow/confirm-log/work/data','dense':'flow/dense-inputs','hold':'horizon/hold/data'}
def four(w):return [int.from_bytes(w[p:p+4],'little') for p in range(len(w)-3)]
def ix(x):
    a,b,c,d=x.to_bytes(4,'little')
    return ((a-2*b)&63,(b-2*c)&63,(c-2*a)&63,(c-2*d)&63,(d-2*b)&63,(d-2*a)&63)
def row3(x):return (x*(0x9e3779b9<<8)&0xffffffff)>>19
def row4(x):return (x*0x9e3779b9&0xffffffff)>>19
def bit(x):return 1<<((x>>24)&31)
class Window:
    def __init__(self,words,mode):
        self.words=words
        assert 17<=len(words)<=192 and all(4<=len(w)<=64 for w in words)
        self.row=row3 if mode=='old' else row4
        freq=Counter()
        for word in words:
            for x in four(word):
                freq[row3(x)]+=1
                freq[row3(x>>8)]+=1
        self.head=defaultdict(list)
        load=Counter()
        self.bits=Counter(); self.table=[[0]*64 for _ in range(6)];free=0
        for j,w in enumerate(words):
            h=row4 if mode=='full' else row3
            off,x=min(enumerate(four(w)), key=lambda t:(freq[row3(t[1])]+freq[row3(t[1]>>8)])*(1+load[h(t[1])]))
            load[h(x)]+=1
            self.head[self.row(x)].append((j,off,x))
            self.bits[self.row(x)]|=bit(x)
            once=twice=0;free=free or 255
            for t,i in zip(self.table,ix(x)):
                twice|=once&t[i];once|=t[i]
            best=(twice&free) or (once&free) or free
            k=best&-best;free^=k
            for t,i in zip(self.table,ix(x)):t[i]|=k
        self.occ=sum(math.prod(sum(bool(x&1<<j) for x in t) for t in self.table) for j in range(8))/64**6
        self.maxbucket=max(map(len,self.head.values()))
        self.excess=(sum(len(self.head.get(self.row(x),())) for w in words for x in four(w) if self.candidate(x))-len(words))/sum(map(len,words))
        self.allow=('lead' if len(words)>64 and not words[0].isascii() and len({w[0] for w in words})==1 else
                    'bucket' if self.excess>1/8 else 'pairs' if self.occ>=1/48 else 'ok')
    def candidate(self,x):
        return self.bits[self.row(x)]&bit(x)
    def probe(self,x):
        t=self.table
        a,b,c,d=x.to_bytes(4,'little')
        return (t[0][(a-2*b)&63]&t[1][(b-2*c)&63]&t[2][(c-2*a)&63]&t[3][(c-2*d)&63]&t[4][(d-2*b)&63]&t[5][(d-2*a)&63])
    def scan(self,doc):
        work=Counter(docs=1,bytes=len(doc))
        xs=four(doc)
        vec=len(doc)>=64 or len(doc)>=32 and not self.candidate(xs[0])
        work['vector']=int(vec)
        until=paid=0
        seen=set();stop=None;any_stop=None;any_fallback=False
        any_until=0
        for pos,x in enumerate(xs):
            if vec and not self.probe(x):continue
            if any_stop is None and not any_fallback:
                cb=self.head.get(self.row(x),())
                if vec:
                    any_until=max(any_until,pos)+12*max(len(cb),1)
                    if any_until>pos+24 and not(pos==0 and any(pos>=o and doc.startswith(self.words[j],pos-o) for j,o,z in cb[:2])):
                        any_fallback=True
                if not any_fallback:
                    work['wChecks']+=len(cb)
                    if any(pos>=o and doc.startswith(self.words[j],pos-o) for j,o,z in cb):any_stop=pos
            if vec:
                work['simdCandidates']+=1
                until=max(until,pos)+12
                if until>pos+96 and stop is None:stop=pos
            if not self.candidate(x):continue
            cb=self.head[self.row(x)]
            work['buckets']+=1;work['cmp']+=len(cb)
            work['sharedRows']+=len(cb)>1
            paid=max(paid,pos)+8*len(cb)
            if paid>pos+64 and stop is None: stop=pos
            for j,o,z in cb:
                if x==z:
                    work['sameAnchor']+=1
                    if pos>=o and doc.startswith(self.words[j],pos-o):
                        work['hit']+=1;seen.add(j)
        work['distinct']=len(seen)
        assert seen=={i for i,w in enumerate(self.words) if w in doc}
        work['stop']=stop is not None
        work['rem']=0 if stop is None else len(doc)-stop
        work['anyReplay']=int(any_fallback)
        return work
@cache
def make(words,mode):return Window(words,mode)
def cases():
    for source,subdir in dirs.items():
        d=D/subdir/'external'
        for line in (d/'index.tsv').read_text().splitlines():
            name,scope,nd,nw=line.split('\t')
            if scope!='literal' or not 17<=int(nw)<=192:continue
            words=tuple(sorted((d/(name+'.rules')).read_bytes().splitlines()))
            if not all(4<=len(w)<=64 for w in words):continue
            docs=(d/(name+'.docs')).read_bytes().splitlines()
            area=source
            if source=='real' and name.split('-')[1] not in ('mid','common','rare'):area='challenge'
            if 'short' not in name and 'medium' not in name and 'long' not in name:continue
            width=next(k for k in ('short','medium','long') if k in name)
            yield area,name,words,docs,width
if __name__=='__main__':
    prior={r['dictionary']:r['v2'] for r in csv.DictReader(open(D/'rethink/third/anchors.tsv'),delimiter='\t')}
    summary=defaultdict(Counter)
    print('area case mode gate pressure maxBucket docs bytes vector simdCandidates buckets sharedRows cmp sameAnchor hit distinct stop rem wChecks anyReplay')
    for source,name,words,docs,width in cases():
        vals=[]
        for mode in ('old','hash','full'):
            model=make(words,mode)
            if source=='real' and mode=='old':
                expected=prior[name.rsplit('-',1)[0]]
                assert ('accepted' if model.allow=='ok' else model.allow)==expected,(name,model.allow,expected)
            r=sum((model.scan(doc) for doc in docs),Counter())
            vals.append((model,r))
            print(source,name,mode,model.allow,round(model.excess,4),model.maxbucket,*(r[k] for k in 'docs bytes vector simdCandidates buckets sharedRows cmp sameAnchor hit distinct stop rem wChecks anyReplay'.split()))
        first=vals[0][0].allow
        second=vals[1][0].allow
        cat=first+'->'+second
        for mode,(model,r) in zip(('old','hash','full'),vals):
            for group in [(source,'all',cat,mode),(source,width,cat,mode)]:
                summary[group]+=r
                summary[group]['sets']+=1
                summary[group]['accepted']+=int(model.allow=='ok')
    print('SUMMARY area width transition mode admitted sets docs bytes vector simdCandidates buckets sharedRows cmp sameAnchor hit distinct stop rem wChecks anyReplay')
    for group,r in sorted(summary.items()):
        print('SUMMARY',*group,*(r[k] for k in 'accepted sets docs bytes vector simdCandidates buckets sharedRows cmp sameAnchor hit distinct stop rem wChecks anyReplay'.split()))
