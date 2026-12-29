#!/usr/bin/env python3
"""Offline models for six-byte prefix probes. Reads fixture text, public map,
and archived counters only. No Matcher worker is run. Counts describe lexical
opportunities, not timings. Run with Python 3.10+ from any directory.
"""
from pathlib import Path
import csv, re, statistics, subprocess
from collections import Counter, defaultdict
from functools import cache
ROOT = Path('/workspace/scratch')
REPO = Path('/workspace/Matcher')
MAP = dict(s.split('\t',1) for s in (REPO/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
FOLD = {k.encode() for k,v in MAP.items() if not v.isascii()}
COARSE = {(b[0],b[1]>>3) for b in FOLD}
PAIRS = {b[:2] for b in FOLD}
arch = subprocess.check_output(['git','-C',REPO,'show','archive/matcher-ongoing-01:validation/diagnosis/results/final-activation.txt'], text=True)
TRACE = {r['case']:r for r in csv.DictReader(arch.splitlines(), delimiter=' ')}
PANELS = [('natural','rethink/mine/compounds'),('real','rethink/third/data'),('vocab','continuum/main/vocab'),('ud','horizon/results/prefix/data')]
def dictionaries(path):
    d=ROOT/path/'external'
    for row in (d/'index.tsv').read_text().splitlines():
        name,scope,nd,nw=row.split('\t')
        rules=(d/(name+'.rules')).read_text().splitlines()
        docs=(d/(name+'.docs')).read_text().splitlines()
        assert len(rules)==int(nw) and len(docs)==int(nd)
        if scope=='mixed':
            words=[]
            for i,rule in enumerate(rules):
                for segment in re.split('[&~]',rule):
                    term=re.sub(r'\{[0-9,]+\}$','',segment).removeprefix(r'\b').removesuffix(r'\b')
                    assert not any(x in term for x in ('|','{','}','\\')),rule
                    words.append(''.join(MAP.get(c,c) for c in term) if i%2 else term)
        else:
            assert scope=='literal',scope
            words=rules
        yield name,tuple(sorted({w.encode() for w in words})),[t.encode() for t in docs]
def key(w):
    x=int.from_bytes(w[:6],'little')<<16
    return x
def longkey(w):
    return int.from_bytes(w[:8],'little')^(w[8]<<24)
def indices(b):
    a,b,c,d=b[1],b[2],b[4],b[5]
    return ((a-b*2)&63,(b-c*2)&63,(c-a*2)&63,(c-d*2)&63,(d-b*2)&63,(d-a*2)&63,
            (b-a*2)&63,(c-b*2)&63,(a-c*2)&63,(d-c*2)&63,(b-d*2)&63,(a-d*2)&63)
@cache
def build(words):
    if len(words)<128 or len(words)>2**20: return 'size'
    if not all(6<=len(w)<=64 and w[0]>>4==14 and w[3]>>4==14 for w in words):return 'width'
    if len(set(w.decode()[-1] for w in words))==1:return 'suffix'
    th=min(len(words)//4,1024)
    if len({w[:3] for w in words})<th:
        if min(map(len,words))<9 or len({w[:6] for w in words})<th:return 'cluster'
        return 'long'
    shift=64-5-(len(words)-1).bit_length()
    tags=Counter();heads=defaultdict(list);home=defaultdict(list)
    def h(k):return (k*0x9e3779b97f4a7c15 & ((1<<64)-1))>>shift
    for w in words:
        k=h(key(w));tags[k]|=1 if len(w)<9 else 2
        heads[h(longkey(w) if len(w)>=9 else key(w))>>1].append(w)
        home[k].append(w)
    if max(map(len,heads.values()))>64:return 'chain'
    tables=[]
    if len(words)<=512:
        tables=[[0]*64 for _ in range(12)]
        load=[0]*8
        for w in words:
            ks=indices(w)
            best=max(range(8),key=lambda j:(sum(bool(t[x]&(1<<j)) for t,x in zip(tables,ks))*6-load[j],j))
            load[best]+=1
            for t,x in zip(tables,ks):t[x]|=1<<best
    return h,tags,heads,home,tables
def simd(b,tables):
    # Equivalent to 12 PairTables rows, VBMI width=64, multiplier=-2.
    a,b,c,d=b[1],b[2],b[4],b[5]
    v=tables[0][(a-2*b)&63]&tables[1][(b-2*c)&63]&tables[2][(c-2*a)&63]
    if v:v&=tables[3][(c-2*d)&63]&tables[4][(d-2*b)&63]&tables[5][(d-2*a)&63]
    if v:v&=tables[6][(b-2*a)&63]&tables[7][(c-2*b)&63]&tables[8][(a-2*c)&63]
    return v and (v&tables[9][(d-2*c)&63]&tables[10][(b-2*d)&63]&tables[11][(a-2*d)&63])
def attempts(doc,table):
    n=len(doc); q=Counter(docs=1,bytes=n)
    h,tags,heads,home,tables=table
    if n>=256 and doc.isascii():return q
    # Original scalar while loop, including all three tags of a dense group.
    groups=[]; start=0; offsets=[]
    while start+14<=n:
        dense=all(doc[start+k]>>4==14 for k in (0,3,6))
        high=start+(9 if dense else 8)
        part=[x for x in range(start,high) if doc[x]>>4==14]
        offsets.extend(part)
        groups.append((start,high,part,dense))
        start=high
    offsets.extend(x for x in range(start,n-5) if doc[x]>>4==14)
    q['scalar']=len(offsets)
    q['badpair']=sum(doc[x+3]>>4!=14 for x in offsets)
    hits=[]
    for x in offsets:
        if any(doc.startswith(w,x) for w in home.get(h(key(doc[x:x+6])),())):hits.append(x)
    stop=hits[0] if hits else n
    q['nohit']=int(not hits)
    candidates=[i for i in range(n-5) if simd(doc[i:i+6],tables)] if tables else []
    if tables:assert set(hits)<=set(candidates)
    def route(begin,end):
        # Stop on the first unchecked candidate after crossing the work budget.
        seen=[]; restart=None
        for x in candidates:
            if x<begin:continue
            if x>end:break
            if len(seen)>6+(x-begin)//12:
                restart=x; break
            seen.append(x)
        scanned=restart if restart is not None else end
        nblocks=1+max(0,min(scanned,n-6)-begin)//64
        if restart is not None:seen.extend(x for x in offsets if restart<=x<=end)
        return seen,nblocks,restart is not None
    if tables:
        work,nblocks,fallback=route(0,n)
        q['simd']=len(candidates);q['restart']=int(fallback)
    else:work=offsets
    q['probes']=len(work)
    for x in work:
        k=h(key(doc[x:x+6])); tag=tags[k]
        if not tag:continue
        q['tag']+=1
        buckets=[]
        if tag&1:buckets.append(k>>1)
        if tag&2 and x+9<=n:
            q['longhash']+=1
            z=h(longkey(doc[x:x+9]))>>1
            if z not in buckets:buckets.append(z)
        actual=[]
        for z in buckets:
            q['head']+=1
            for w in heads.get(z,()):
                q['cmp']+=1
                q['eq6']+=doc[x:x+6]==w[:6]
                if doc.startswith(w,x):actual.append(w)
        expected=[]
        for w in home[k]:
            q['homecmp']+=1
            if doc.startswith(w,x):expected.append(w)
        assert sorted(actual)==expected,(x,actual,expected)
        q['hits']+=len(actual)
        q['sixhits']+=sum(len(w)==6 for w in actual)
    # First probe estimates apply only to literal first queries.
    def scalar_to(end):
        for lo,hi,part,dense in groups:
            if dense and lo<=end<hi:return sum(i<hi for i in offsets)
        return sum(i<=end for i in offsets)
    if tables:
        q['first']=scalar_to(stop)
        q['at0']=int(stop==0)
        for skip in (0,1,2,4):
            cut=groups[skip-1][1] if 0<skip<=len(groups) else 0 if not skip else n
            if stop>=cut and n-cut>=69:
                seen,blocks,fall=route(cut,stop)
                q[f'use{skip}']=1;q[f'blk{skip}']=blocks
                q[f'cost{skip}']=sum(i<cut for i in offsets)+len(seen)
                q[f'early{skip}']=int(stop<cut+16 and stop<n)
            else:q[f'cost{skip}']=q['first']
            q[f'saved{skip}']=int(stop<cut and stop<n)
    return q
def foldwork(doc):
    # Existing NON_ASCII_FOLD exact fallback and VBMI 64-lane preprocessing.
    keys={};chs={};at=0
    for c in doc.decode():
        b=c.encode();chs[at]=b
        if b in FOLD:keys[at]=b
        at+=len(b)
    r=Counter(docs=1,bytes=len(doc),changes=int(bool(keys)),chars=len(chs),nonascii=sum(b[0]>127 for b in chs.values()))
    base=0
    if len(doc)>=128:
        while base+65<=len(doc):
            cand=[i for i in range(base,base+64) if (doc[i],doc[i+1]>>3) in COARSE]
            if len(cand)>8:break
            r['blocks']+=1;r['checks']+=len(cand)
            if any(i in keys for i in cand):
                r['early']+=1;return r
            base+=64
    end=min(keys,default=len(doc))
    r['suffix']=sum(1 for p in chs if base<=p<=end)
    r['leaders']=sum(1 for p,b in chs.items() if base<=p<=end and b[0]>=192)
    r['lookup']=sum(1 for p,b in chs.items() if base<=p<=end and b[:2] in PAIRS)
    return r
def out(name,r,keys):
    print(name,*(r[k] for k in keys.split()))
if __name__=='__main__':
    allrows={};admit=defaultdict(Counter); fold={}
    print('panel/case terms max6chain docs bytes scalar badpair simdCandidates retries actualProbes tags longHashes heads comparisons equal6 hits sixHits homeComparisons')
    for panel,d in PANELS:
        for name,words,docs in dictionaries(d):
            if panel=='natural' and not name.startswith(('ja-','ko-','zh-')):continue
            table=build(words)
            if panel=='natural' and '-medium-' in name:
                assert TRACE[name]['index'].startswith('prefix')==(not isinstance(table,str)),name
            if isinstance(table,str):
                admit[panel][table]+=1
                parts=[w for w in words if not w.isascii()]
                if parts and len(words)-len(parts)>=2 and all(all(b>=128 for b in p) for p in parts):
                    if not isinstance(build(tuple(parts)),str):admit[panel]['split']+=1
                continue
            admit[panel]['vbmi' if table[-1] else 'scalar']+=1
            if panel=='natural':
                lang,size,_=name.split('-')
                if (lang,size) not in fold:fold[lang,size]=sum(map(foldwork,docs),Counter())
                assert fold[lang,size]['changes']==0
            r=sum((attempts(doc,table) for doc in docs),Counter())
            if panel=='natural' and '-medium-' in name:
                assert r['hits']==int(TRACE[name]['hit']),(name,r['hits'],TRACE[name]['hit'])
                if not table[-1]:
                    assert all(r[k]==int(TRACE[name][t]) for k,t in [('probes','pcheck'),('tag','pverify'),('cmp','pcmp')]),name
            allrows[panel,name]=(bool(table[-1]),r)
            out(f'{panel}/{name} {len(words)} {max(map(len,table[3].values()))}',r,'docs bytes scalar badpair simd restart probes tag longhash head cmp eq6 hits sixhits homecmp')
    print('ELIGIBILITY fixtures by panel')
    for name,c in admit.items():print(name,dict(c))
    print('NORMALIZATION by distinct document set, assuming one full scan each')
    print('case docs bytes characters nonAscii nonAsciiFoldChanges clearedBlocks sparseChecks scalarSuffixChars suffixLeaders exactSecondByteCandidates')
    for (lang,band),r in fold.items():out(lang+'-'+band,r,'docs bytes chars nonascii changes blocks checks suffix leaders lookup')
    print('FULL SCANS by stream')
    print('case docs bytes scalar badpair vbmiCandidates retries probes tag longhash heads comparisons equal6 hits sixHits homeComparisons')
    for panel in ('natural','vocab','ud'):
        for sim in (True,False):
            r=sum((r for (p,n),(fast,r) in allrows.items() if p==panel and fast==sim),Counter())
            out(panel+('-vbmi' if sim else '-scalar'),r,'docs bytes scalar badpair simd restart probes tag longhash head cmp eq6 hits sixhits homecmp')
    print('FIRST LITERAL ONLY. Delay SIMD by k scalar blocks (8 or 9 bytes), use at least 69 remaining bytes.')
    print('case docs nohit hit0 oldScalarTags [for k=0,1,2,4: simdDocs blocks preCutHits simdHitsWithin16 totalTags]')
    for panel in ('vocab','ud'):
        for part in ('all','short','medium','long','head','tail'):
            def selected(name):
                lang,band,key=name.split('-')
                return part in ('all',band,'head' if key.startswith(('head','top')) else 'tail')
            r=sum((r for (p,n),(fast,r) in allrows.items() if p==panel and fast and selected(n)),Counter())
            out(panel+'-'+part,r,'docs nohit at0 first '+' '.join(f'use{k} blk{k} saved{k} early{k} cost{k}' for k in (0,1,2,4)))
    path=Path(__file__).with_name('runs')/'natural-cjk-aa.tsv'
    if path.exists():
        units=defaultdict(list)
        for row in csv.DictReader(path.open(),delimiter='\t'):
            name,api=row['cell'].split('/')[1:]
            units[name,api].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
        print('NATURAL A/A baseline CPU median ns per document, summed across available cells')
        for band in ('all','short','medium','long'):
            weights=Counter(); n=Counter()
            for (name,api),times in units.items():
                if band!='all' and '-'+band+'-' not in name:continue
                route=('other' if ('natural',name) not in allrows else 'vbmi' if allrows['natural',name][0] else 'scalar')
                weights[route]+=statistics.median(times);n[route]+=1
            print(band, sum(n.values()), *(f'{k}={n[k]}/{weights[k]/sum(weights.values()):.2%}' for k in ('vbmi','scalar','other')))
