"""Logical work for ordinary raw, Normalize and alternating literal scopes on 7859a5c6."""
import csv, sys, re
from collections import Counter, deque
from pathlib import Path
from itertools import product
from hashlib import sha256
repo, panel = map(Path, sys.argv[1:])
data = panel/'data/external'
mapping = dict(line.split('\t',1) for line in (repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if line)
assert all(len(k)==1 and v and not re.search('[A-Z]',v) for k,v in mapping.items())
assert all(mapping.get(chr(c),chr(c))==chr(c).lower() for c in range(128))
enc = str.encode
def fold(s):
    return enc("".join(mapping.get(c,c) for c in s))
def project(text):
    parts=[]; starts=[]; ends=[]; offset=0
    for ch in text:
        blob=enc(mapping.get(ch,ch))
        parts.append(blob)
        starts.extend([offset]*len(blob))
        offset+=len(enc(ch))
        ends.extend([offset]*len(blob))
    return b''.join(parts),starts,ends

class AC:
    def __init__(self,words):
        go=[{}]; out=[[]]
        for i,w in enumerate(words):
            state=0
            for b in w:
                nex=go[state].get(b)
                if nex is None:
                    go[state][b]=nex=len(go); go.append({}); out.append([])
                state=nex
            out[state].append((len(w),i))
        fail=[0]*len(go)
        queue=deque(go[0].values())
        while queue:
            state=queue.popleft()
            for b,nex in go[state].items():
                queue.append(nex)
                f=fail[state]
                while f and b not in go[f]:
                    f=fail[f]
                fail[nex]=go[f].get(b,0)
                out[nex].extend(out[fail[nex]])
        self.go,self.out,self.fail=go,out,fail
    def hits(self,text):
        go,out,fail=self.go,self.out,self.fail
        state=0
        for end,b in enumerate(text,1):
            while state and b not in go[state]:
                state=fail[state]
            state=go[state].get(b,0)
            for width,i in out[state]:
                yield i,end-width,end

def check(words,ac,text,tot):
    src=enc(text)
    normalized, starts, ends = project(text)
    expected={}
    for i,(w,k) in enumerate(words):
        if i%2:
            at=normalized.find(k)
            if at>=0: expected[i]=(starts[at],ends[at+len(k)-1])
        else:
            at=src.find(w)
            if at>=0: expected[i]=(at,at+len(w))
    got={}; rejected=set()
    for i,lo,hi in ac.hits(normalized):
        tot['postings']+=1
        if i in got: continue
        a,b=starts[lo],ends[hi-1]
        if i%2==0:
            tot['checks']+=1
            if src[a:b]!=words[i][0]:
                tot['rejects']+=1;rejected.add(i); continue
            if i in rejected: tot['later_raw']+=1
        got[i]=(a,b)
    assert expected==got,(text,expected,got)
    tot['rules_checked']+=len(words)
    tot['outputs']+=len(expected)
    tot['docs']+=1
    tot['bytes']+=len(src)
    tot['normalized']+=len(normalized)
    return expected,src,normalized

def kind(words):
    raw=[w for w,k in words[::2]]
    keys=[k for w,k in words]
    nkeys=set(keys)
    changed=sum(w!=k for w,k in words[::2])
    rawmax=max(map(len,raw))
    fan=max(Counter(keys).values())
    # The crossed inputs contain at least two distinct spellings in each scope.
    assert len(set(raw))>1 and len(set(keys[1::2]))>1
    gate=rawmax<=64 and fan<8
    folded=(len(nkeys)>=4 and all(re.search(b'[a-z]',k) for k in nkeys)
            and (len(nkeys)>64 or sum(map(len,nkeys))<=512)
            and len({k[0] for k in nkeys if k[0]<128})>=4)
    form='fallback' if not gate else 'ascii-fold' if folded else 'project'
    return form,rawmax,changed,len(keys)-len(nkeys),fan

def process():
    summaries={}
    records=[]
    unique={}
    for kind0,name,language,band,scale,n,size,_ in csv.reader((panel/'cross.tsv').open(),delimiter='\t'):
        terms=(data/f'{name}-literal.rules').read_bytes()
        assert all((data/f'{name}-{label}.rules').read_bytes()==terms for label in ('expression','mixed','normalize'))
        source=(data/f'{name}-mixed.docs').read_bytes()
        assert all((data/f'{name}-{label}.docs').read_bytes()==source for label in ('expression','literal','normalize'))
        lines=terms.decode().splitlines()
        assert not any(re.search(r'[&|~{}\\]',t) for t in lines) and len(set(lines))==int(size)==len(lines)
        words=[(enc(w),fold(w)) for w in lines]
        f,maxraw,changed,aliases,fan=kind(words)
        unique[sha256(terms).hexdigest()]=(f,maxraw,changed,aliases,fan)
        stat=Counter()
        ac=AC(k for _,k in words)
        raw_asc=any(w.isascii() for w,k in words[::2])
        norm_asc=any(k.isascii() for w,k in words[1::2])
        normal_only_nonascii=not all(k.isascii() for w,k in words)
        for text in source.decode().splitlines():
            expected,src,normalized=check(words,ac,text,stat)
            assert len(src)<=32768
            identity=len(src)<=64 and not any(c in mapping for c in text)
            if identity:
                old=len(src);stat['identity']+=1
            elif src.isascii():
                old=raw_asc*len(src)+norm_asc*len(normalized)
                if not (raw_asc and norm_asc):stat['prune']+=1
            else:
                old=len(src)+len(normalized)
            stat['before']+=old
            stat['after']+=old if f=='fallback' else len(normalized)
            stat['double']+=int(old==len(src)+len(normalized))
            # Each normalized-only dictionary with any non-ASCII word excludes the
            # existing Stream fast path, even when other words are ASCII.
            if normal_only_nonascii:
                stat['norm_nonstream']+=sum(normalized.find(k)!=-1 for w,k in words)
            if len(expected)==len(words): stat['all']+=1
        assert stat['docs']==int(n)
        for key in ('total',f,band,kind0,('ineligible' if f=='fallback' else 'eligible'),(f,band)):
            summaries.setdefault(key,Counter()).update(stat)
        records.append((name,kind0,band,f,size,maxraw,changed,aliases,fan,stat))
    assert len(unique)==48
    print('source vocabularies',len(unique),'changed raw keys',sum(x[2] for x in unique.values()),'changed vocabularies',sum(x[2]>0 for x in unique.values()),'aliases',sum(x[3] for x in unique.values()),'alias vocabularies',sum(x[3]>0 for x in unique.values()),'worst fanout',max(x[4] for x in unique.values()))
    print(Counter(x[0] for x in unique.values()))
    cols='docs rules_checked bytes normalized before after double identity prune postings checks rejects later_raw outputs all norm_nonstream'.split()
    with open('exposure.tsv','w') as handle:
        writer=csv.writer(handle,delimiter='\t',lineterminator='\n')
        writer.writerow('name family length form rules raw_max raw_changed aliases fanout'.split()+cols)
        for *tag,stats in records:
            writer.writerow(tag+[stats[k] for k in cols])
    print('group',*cols)
    for key,stats in summaries.items():
        print(key,*[stats[k] for k in cols])
def adversary():
    stats=Counter()
    pools=[
        ('ffi','f','fi','fi','F','i','ﬃ','ﬃ','FFI','ii','K','K','k','Ａ','A','a'),
        ('ß','s','ss','SS','s','ß','S','S','sS','sS','ẞ','sß','ßS','ßs'),
        ('AA','aa','a','A','Aa','aA','Ａ','Ｂ','aA','aaA','ba','bA','a','Aa'),
        ('Α','Α','α','θα','θα','Ａ','Θ','α','Αα','ΑΑ','ΘΑ','αΑ'),
    ]
    for terms in pools:
        words=[(enc(w),fold(w)) for w in terms]
        ac=AC(k for w,k in words)
        letters=sorted(set(''.join(terms)+'-'))
        for size in range(5):
            for doc in product(letters,repeat=size):
                check(words,ac,''.join(doc),stats)
    print('counterexample search',dict(stats))
process()
adversary()
