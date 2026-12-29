#!/usr/bin/env python3
"""9b9fdadf controls. Offline replay of numbered generators, no matcher or timers."""
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median
import csv, os, math, sys, subprocess, re, hashlib

MASK=(1<<64)-1
DATA=Path(os.environ.get('MATCHER_BENCH_DATA','/workspace/scratch/recover-panel/target/bench-data'))
class Stream:
    def __init__(self,x):self.s=x
    def pick(self,n):
        self.s=(self.s*6364136223846793005+1)&MASK
        return (self.s>>32)%n
    def word(self,alphabet,m):return ''.join(alphabet[self.pick(len(alphabet))] for _ in range(m+self.pick(6)))

def varied(suite,script,n):
    alphabet={
        'cyrillic':'абвгдеёжзийклмнопрстуфхцчшщъыьэюя',
        'ascii':'abcdefghijklmnopqrstuvwxyz',
        'mixed':'abcdefgáéüλβγδεжзиклمنعكل深圳山河海空🌎🌱🍋🚲',
        'han':'山水木石月日天空花草秋夏春冬雨风雪云星海河林湖江树沙竹青蓝红绿黄白黑金土火东西南北左右上下明夜光晨夕松柏梅兰鱼鸟',
    }[script]
    case=f'{script}-literal-{n}'
    seed=0xcbf29ce484222325
    for b in (suite+case).encode():seed=((seed^b)*0x100000001b3)&MASK
    rules,text=Stream(seed),Stream(MASK^seed)
    words=[rules.word(alphabet,4) for _ in range(n)]
    docs=[]
    for r in range(24):
        k=(3,20,180)[r%3]+text.pick(3)
        docs.append(' '.join(words[text.pick(n)] if (False,i==0,i+1==k,i%3==0)[r%4] else text.word(alphabet,1) for i in range(k)))
    assert len(set(docs))==24
    return words,docs

def windows(word):
    return [int.from_bytes(word[p:p+4],'little') for p in range(max(1,len(word)-3))]
def h3(x):return ((x*(0x9e3779b9<<8))&0xffffffff)>>19
def h4(x):return ((x*0x9e3779b9)&0xffffffff)>>19
def bit(x):return 1<<((x>>24)&31)

def anchors(words):
    freq=Counter()
    for w in words:
        for x in windows(w) if len(w)>3 else ():
            freq[h3(x)]+=1
            freq[h3(x>>8)]+=1
    load=Counter()
    result=[]
    for w in words:
        offset,x=min(enumerate(windows(w)),key=lambda t:(freq[h3(t[1])]+freq[h3(t[1]>>8)])*(1+load[h3(t[1])]))
        load[h3(x)]+=1
        result.append((w,offset,x))
    return result

def buckets(entries,h):
    table=defaultdict(list)
    bits=Counter()
    for w,offset,x in entries:
        table[h(x)].append((w,offset,x))
        bits[h(x)]|=0xffffffff if len(w)==3 else bit(x)
    checks=sum(len(table[h(x)]) for w,_,_ in entries for x in windows(w) if bits[h(x)]&bit(x))
    return table,bits,checks-len(entries)
def preflight(name,words):
    words=sorted(w.encode() for w in words)
    assert len(set(words))==len(words)
    size=sum(map(len,words))
    entries=anchors(words)
    triple=any(len(w)==3 for w in words)
    old=buckets(entries,h3)
    new=buckets(entries,h3 if triple else h4)
    print('sample',name,len(words),size,min(map(len,words)),size//8,*(f'{cost}/{max(map(len,b.values()))}/{"OK" if cost<=size//8 else "NO"}' for b,_,cost in (old,new)))
    return entries,new
def simulate_covered():
    words=['card','payment','declined']+[f'token{i:04}' for i in range(508)]
    docs=['card payment','no update','card card','payment declined','CARD','card payment declined','card','transfer']
    entries,(table,bits,_)=preflight('covered',words)
    max_offset=max(o for w,o,x in entries)
    print('covered anchors',entries[:3],'max_offset',max_offset)
    pad='ordinary account activity remains unchanged. '*200
    print('independent-delete document lengths',*[len(d) for d in (pad,pad+'card payment card',pad+'trans-fer')])
    # Actual first-match and witness probes, counting rejected lanes after a hit.
    for any_hit in (True,False):
        total=Counter()
        for doc in map(str.encode,docs):
            pos=until=0
            limit=math.inf
            best=None
            work=Counter(rows=1,bytes=len(doc))
            def probe(p):
                nonlocal until,limit,best
                x=int.from_bytes(doc[p:p+4],'little')
                work['probes']+=1
                if bits[h4(x)] & bit(x):
                    work['candidates']+=1
                    if p>limit:return False
                    bucket=table[h4(x)]
                    until=max(until,p)+8*len(bucket)
                    assert until<=p+64 # would request suffix fallback
                    work['buckets']+=1
                    for w,off,y in reversed(bucket):
                        work['entries']+=1
                        start=p-off
                        if start>=0 and x==y and doc.startswith(w,start):
                            work['hits']+=1
                            hit=(start,start+len(w))
                            if best is None or hit<best:best=hit
                            limit=0 if any_hit else min(max_offset,best[1]-3) if best[0]==0 else best[0]+max_offset
                return True
            while pos<=limit and pos+11<=len(doc):
                if not all(probe(pos+i) for i in range(8)):break
                pos+=8
            else:
                while pos<=limit and pos+4<=len(doc):
                    probe(pos)
                    pos+=1
                if pos<=limit and pos+3==len(doc):probe(pos)
            matches=sorted((doc.index(w),doc.index(w)+len(w)) for w,_,_ in entries if w in doc)
            # Each positive is a terminal at position zero, so first and earliest agree.
            assert best==next(iter(matches),None) and (best is None or best[0]==0)
            work['dfa_bytes']=len(doc) if not best else best[1]
            total+=work
            print('covered','is_match' if any_hit else 'find',doc,dict(work))
        print('covered sum','is_match' if any_hit else 'find',dict(total))
def cyrillic(suite):
    words,docs=varied(suite,'cyrillic',2048)
    words=sorted(set(words))
    witness=[];used=set()
    for w in words:
        if not used.intersection(w):
            witness.append(w)
            used.update(w)
            if len(witness)==4:break
    assert len(witness)==4
    letters=set(''.join(words))
    lead={w.encode()[0] for w in words}
    internals={w[:p] for w in words for p in range(len(w))}
    size=4*len(internals)*(len(letters)+1)
    assert size<=2<<20 and len(lead)<=3
    print('charwise',suite,len(words),'disjoint',witness,'leads',lead,'stride',len(letters)+1,'internal',len(internals),'bytes',size)
    counts=Counter()
    for doc in docs:
        assert doc.encode()[0] in lead
        hits=sorted((doc.index(w)+len(w),doc.index(w)) for w in words if w in doc)
        end,start=hits[0] if hits else (len(doc),0)
        if hits:
            live=any(doc[p:end] in internals for p in range(max(0,end-9),start))
            counts['live']+=live
        s=doc[:end]
        counts.update(dict(docs=1,hits=int(bool(hits)),total_bytes=len(doc.encode()),reads=len(s.encode()),scalars=len(s),spaces=s.count(' '),cells=sum(c in letters for c in s)))
    print('walk',suite,dict(counts))
def list_preflights():
    print('sample name terms bytes minWidth budget oldExtra/maxBucket/admission newExtra/maxBucket/admission')
    for size in [128,1024,4096,16384,32768]:
        src=(DATA/f'en-{size}.txt').read_text().splitlines()
        assert min(map(len,src))==3 and all(w.isascii() for w in src)
        print('fixed three-byte',size,sum(len(w)==3 for w in src))
    for size in [128,1024,4096,32768]:
        src=(DATA/f'zh-{size}.txt').read_text().splitlines()
        print('zh',size,'initials',len(set(w[0] for w in src)),'target',min(size//4,1024),'minWidth',min(len(w.encode()) for w in src))
    for suite in ['varied','varied-holdout']:
        cyrillic(suite)
        for script in ['ascii','mixed','han','cyrillic']:
            for size in [32,2048]:
                words,docs=varied(suite,script,size)
                if size>192 and not any(w.isascii() for w in words):
                    print('excluded by alphabet or route',suite,script,size)
                    continue
                if len(set(words))!=size:
                    print('duplicates',suite,script,size)
                    continue
                print('control',suite,script,size,'ascii',sum(w.isascii() for w in words),'unique_leads',len(set(w.encode()[0] for w in words)),'docs',len(docs),'max',max(len(d.encode()) for d in docs))
                preflight(f'{suite}/{script}-{size}',words)
    simulate_covered()

if __name__=='__main__':
    list_preflights()
