"""Static full-document evidence model. No engine invocation, timing or corpus excerpts."""
from pathlib import Path
from collections import Counter, defaultdict
from statistics import median
from hashlib import sha256
import csv, re

here=Path(__file__).resolve().parent
O=here.parents[1]
S=O.parent
norm=dict(x.split('\t') for x in (O/'eleventh/proof/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
fold=str.maketrans(norm)
edge=(O/'ninth/adjacent/cached/debug/build/matcher_rs/3fc3713ddf251334/out/word_edges.bin').read_bytes()
assert sha256(edge).hexdigest()=='85de17475c33c1722f69abbfd39b22fdce76a0be2621544bf4c518962acb8e71'
def word(c): return edge[ord(c)]&1
roots={'case':'continuum/unstable/novel','books':'ongoing/eleventh/books/fixed/data','vocab':'ongoing/twelfth/vocabulary/prepared/data','software':'ongoing/tenth/held/data'}
def parse(lines):
    # Only for alternating raw/NORMALIZE grammar used by the supplied fixtures.
    facts={}
    rules=[]
    for i,line in enumerate(lines):
        raw=i%2==0
        p=[];v=[]
        for marker,part in re.findall(r'(^|[&~])([^&~]+)',line):
            count=2 if part.endswith('{2,}') else 1
            alts=set()
            for term in part.removesuffix('{2,}').split('|'):
                g=term.startswith(r'\b')
                if g:
                    assert term.endswith(r'\b')
                    term=term[2:-2]
                assert term and not any(c in term for c in '{}\\')
                if not raw:term=term.translate(fold)
                guard=(word(term[0]) | 2*word(term[-1])) if g else 0
                alts.add((term,guard))
            # Compiled evidence always receives the union of duplicate guards.
            assert len({t for t,g in alts})==len(alts)
            key=(raw,count,tuple(sorted(alts)))
            (v if marker=='~' else p).append(facts.setdefault(key,len(facts)))
        assert p
        rules.append((p,v))
    rows=defaultdict(list)
    for f,(raw,n,alts) in enumerate(facts):
        assert n==1 or len(alts)==1
        for w,g in alts:
            rows[w].append((f,raw,n,g))
    bykey=defaultdict(dict)
    for w,entries in rows.items():
        key=w.translate(fold)
        assert key==w or all(raw for f,raw,n,g in entries)
        bykey[key][w]=entries
    return dict(bykey),list(facts),rules

def corpus():
    for family,rel in roots.items():
        root=S/rel/'external'
        for row in (root/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=row.split('\t')
            if kind!='mixed':continue
            if family=='software': width='all'; band=name.split('-')[-1]
            else: width,band=name.split('-')[-2:]
            lines=(root/(name+'.rules')).read_text().splitlines()
            docs=(root/(name+'.docs')).read_text().splitlines()
            assert len(lines)==int(nw) and len(docs)==int(nd)
            groups,facts,rules=parse(lines)
            keys=[k.encode() for k,rows in groups.items() for _ in rows]
            folded=(len(keys)>=4 and all(re.search(b'[a-z]',k) and not re.search(b'[A-Z]',k) for k in keys)
                    and (len(keys)>64 or sum(map(len,keys))<=512)
                    and len({k[0] for k in keys if k[:1].isascii()})>=4)
            if family=='case' and not folded: continue
            yield family,name,width,band,docs,groups,facts,rules,folded

def masks(data, keys, W=64):
    """Lexical positions from byte-equality bitsets, tested against independent finds."""
    words={k:k.encode() for k in keys}
    stride=W-max(map(len,words.values()))+1
    alphabet=set(b''.join(words.values()))
    out=defaultdict(list)
    pos=0
    while pos<len(data):
        window=data[pos:pos+W]
        used=stride if pos+W<len(data) else len(window)
        eq=defaultdict(int)
        for i,b in enumerate(window): eq[b]|=1<<i
        for k,w in words.items():
            m=(1<<used)-1
            for off,b in enumerate(w):m &= eq[b]>>off
            while m:
                i=(m&-m).bit_length()-1
                out[k].append(pos+i)
                m&=m-1
        pos+=used
    return out

def positions(normal,k):
    i=normal.find(k)
    while i>=0:
        yield i
        i=normal.find(k,i+1)

def approve(text,i,j,g):
    return not ((g&1 and i and word(text[i-1])) or (g&2 and j<len(text) and word(text[j])))
def model(groups, docs, mode):
    take={k:rs for k,rs in groups.items() if (mode=='whole' or len(k.encode())<=3)}
    if not take:return Counter()
    enc={k:k.encode() for k in take}
    A=set(b''.join(enc.values()))
    L=max(map(len,enc.values()))
    stride=65-L
    assert stride>0
    C=Counter(keys=len(take),alpha=len(A),maxlen=L,terms=sum(map(len,enc.values())),allkeys=len(groups),rows=sum(map(len,take.values())),sets=1)
    for k,rs in take.items():
        for w,entries in rs.items():
            one=all(n==1 for f,raw,n,g in entries)
            free=all(not g and (not raw or w==k and not re.search('[a-z]',k)) for f,raw,n,g in entries)
            C['free1']+=one and free
            C['once']+=one
            C['guardrows']+=any(g for f,raw,n,g in entries)
            C['rawrows']+=any(raw for f,raw,n,g in entries)
    for text in docs:
        normal=text.translate(fold)
        data=normal.encode()
        borrowed=text.encode().lower()==data and all(ch not in norm or ch.isascii() for ch in text)
        native_retire=len(text.encode())>=384 # counted folded DFA only, corrected by caller for controls
        if not any(n>1 for rs in groups.values() for entries in rs.values() for f,r,n,g in entries):
            native_retire=len(text.encode())>=4096
        C.update(docs=1,srcbytes=len(text.encode()),bytes=len(data),borrowed=borrowed,retire_rows=native_retire,ascii_docs=text.isascii())
        idx=[];offset=0;src=[];stop=[]
        for i,ch in enumerate(text):
            for part in norm.get(ch,ch):
                idx.append(offset);offset+=len(part.encode())
                src.append(i);stop.append(i+1)
        assert offset==len(data)
        start=0;tiles=[]
        while start<len(data):
            block=data[start:start+64]
            used=stride if start+64<len(data) else len(block)
            tiles.append((start,used,block))
            start+=used
        occ={k:list(positions(normal,k)) for k in groups}
        C['allhits']+=sum(map(len,occ.values()))
        if mode=='whole' and len(take)<=64:
            check=masks(data,take)
            assert all([idx[p] for p in occ[k]]==check[k] for k in take)
        # Static vector map materializes A masks. 'present' is an oracle lower bound.
        C['blocks']+=len(tiles)
        C['eq']+=len(tiles)*len(A)
        C['present']+=sum(len(A.intersection(block)) for _,_,block in tiles)
        C['allcmp']+=len(tiles)*len(take)
        C['alland']+=len(tiles)*(C['terms']-len(take))
        C['read']+=sum(len(t[2]) for t in tiles)
        empty=[True]*len(tiles)
        maybe=[set() for _ in tiles]
        until={}
        for k,rs in take.items():
            where=occ[k]
            C['hits']+=len(where)
            for p in where:
                t=min(idx[p]//stride,len(tiles)-1)
                empty[t]=False
                maybe[t].add(k)
            # A lexical occurrence can refer to several original spellings. Each
            # subscriber needs its own accepted first or nth end. A key stops only
            # when all rows are complete. No visits from another spelling credited.
            ended=[]
            for w,entries in rs.items():
                nvis=len(where)
                C['events']+=nvis
                if not where:continue
                reached=[]
                base_end=nvis
                for f,raw,n,g in entries:
                    accepts=[]
                    for at,p in enumerate(where):
                        q=p+len(k)
                        i,j=src[p],stop[q-1]
                        if raw and text[i:j]!=w:
                            C['raw_fail']+=1;continue
                        if g and not (approve(text,i,j,g) if raw else approve(normal,p,q,g)):
                            C['edge_fail']+=1;continue
                        accepts.append(at+1)
                    C['approvals']+=len(accepts)
                    C['trials']+=nvis
                    C['rawtrials']+=nvis*raw
                    C['guardtrials']+=nvis*bool(g)
                    C['guard_touched']+=bool(g)
                    C['needed']+=min(len(accepts),n)
                    C['complete']+=len(accepts)>=n
                    C['unmet']+=len(accepts)<n
                    C['counted_partial']+=n>1 and 0<len(accepts)<n
                    C['counted_none']+=n>1 and not accepts
                    C['counted_true']+=n>1 and len(accepts)>=n
                    reached.append((n,accepts))
                limit=max((a[n-1] if len(a)>=n else nvis+1) for n,a in reached)
                C['first_ok']+=limit==1
                C['row_hits']+=1
                C['row_done']+=limit<=nvis
                C['first_skips']+=(nvis-1) if limit==1 else 0
                C['first_candidates']+=all(n==1 for n,a in reached)
                C['row_required']+=min(limit,nvis)
                if native_retire:
                    for e in range(1,nvis+1):
                        if all(e in a and (n==1 or len(a)>=n and a[n-1]==e) for n,a in reached):
                            base_end=e
                            break
                C['native_visits']+=base_end
                C['native_targets']+=base_end*len(entries)
                for n,a in reached:
                    C['native_approvals']+=sum(t<=base_end for t in a)
                ended.append(limit)
            if where:
                last=max(ended)
                if last<=len(where):
                    until[k]=min(idx[where[last-1]]//stride,len(tiles)-1)
        C['empty']+=sum(empty)
        C['nonzero']+=sum(map(len,maybe))
        C['no_hit']+=all(empty)
        for i,(start,used,block) in enumerate(tiles):
            active=[v for k,v in enc.items() if until.get(k,i)>=i]
            C['livecmp']+=len(active)
            C['liveand']+=sum(len(w)-1 for w in active)
            C['livealpha']+=len(set(b''.join(active)))
            C['livepresent']+=len(set(block).intersection(b''.join(active)))
            C['zero_pairs']+=sum(w[:2] not in block for w in active)
    return C

if __name__=='__main__':
    results=[]
    for family,name,width,band,docs,groups,facts,rules,folded in corpus():
        for mode in ('whole','le3'):
            if mode=='whole' and sum(map(len,groups.values()))>64: continue
            counts=model(groups,docs,mode)
            if counts: results.append((family,name,width,band,mode,folded,counts))
    fields=sorted({k for *_,c in results for k in c})
    with (here/'counts.tsv').open('w') as fp:
        print('family','name','width','band','mode','folded',*fields,sep='\t',file=fp)
        for *key,c in results:print(*key,*(c[k] for k in fields),sep='\t',file=fp)
    print('family width band mode',*fields)
    grouped=defaultdict(Counter)
    for family,name,width,band,mode,folded,c in results:
        grouped[family,width,band,mode]+=c
    for key,c in sorted(grouped.items()):
        print(*key,*(c[k] for k in fields))
