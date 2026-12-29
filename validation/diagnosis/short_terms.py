"""Static scan census for generated expression fixtures. No matcher binaries needed."""
from collections import Counter
import re
from pathlib import Path
import sys,csv
base=Path('/workspace/scratch')
mapping=dict(s.split('\t',1) for s in Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
def normal(s): return ''.join(mapping.get(c,c) for c in s)
def terms(rule):
    for seg in re.split(r'[&~]', rule):
        for alt in re.sub(r'\{[0-9,]+\}$','',seg).split('|'):
            w=alt.removeprefix(r'\b').removesuffix(r'\b')
            assert w and not any(ch in w for ch in '\\{}'),(rule,w)
            yield w
def plan():
    for name, d in [('novel','continuum/unstable/novel'), ('language','continuum/unstable/language'),('natural','rethink/mine/compounds'), ('fresh','flow/data'), ('confirm','flow/confirm-log/work/data'), ('hold','horizon/hold/data'),('ordinary','horizon/scope-log/ordinary'),('alternate','rethink/mine/data'),('veto','continuum/plan/veto')]:
        root=base/d/'external'
        for row in (root/'index.tsv').read_text().splitlines():
            case,scope,docs,pattern_count=row.split('\t')
            if scope!='mixed' and scope!='expression': continue
            lang,band,tag=case.split('-',2)
            rules=(root/(case+'.rules')).read_text().splitlines()
            raw=set(); folded=set()
            for i,rule in enumerate(rules):
                if scope=='mixed' and i%2:folded.update(normal(w) for w in terms(rule))
                else:raw.update(terms(rule))
            keys=sorted(set(normal(w) for w in raw)|folded)
            source=sorted(raw|folded)
            unstable=any(normal(w)!=w for w in raw)
            docs=(root/(case+'.docs')).read_text().splitlines()
            yield name,lang,band,tag,rules,keys,source,unstable,docs

def prefix_table(words):
    indices=[(0,1),(1,2),(2,0),(2,3),(3,1),(3,0),(1,0),(2,1),(0,2),(3,2),(1,3),(0,3)]
    t=[[0]*64 for _ in indices]
    used=[0]*8
    widths=sorted(set(len(w) for w in words if len(w)<4))
    groups={key:i for i,key in enumerate(widths)}
    for word in words:
        chars=[x&~32 for x in word[:4]]
        keys=[(chars[i]-2*chars[j])&63 if max(i,j)<len(chars) else None for i,j in indices]
        if len(chars)<4: best=groups[len(chars)]
        else: best=max(range(len(groups),8),key=lambda b:(sum(bool(t[i][k]&(1<<b)) for i,k in enumerate(keys))*6-used[b],b))
        used[best]+=1
        for row,k in zip(t,keys):
            if k is None:
                for i in range(64):row[i]|=1<<best
            else: row[k]|=1<<best
    return t,indices

def probe_docs(words,docs):
    t,indices=prefix_table(words)
    terms2={w[:2] for w in words if len(w)==2}
    terms3={w[:3] for w in words if len(w)==3}
    terms4={w[:4] for w in words if len(w)>=4}
    n2=n3=n4=possible=length=actual=left=total=0
    for doc in docs:
        data=normal(doc).encode()
        chars=[c&~32 for c in data]
        total+=len(data)
        count=0; resumed=False
        for x in range(len(data)-3):
            length+=1
            hits=(data[x:x+2] in terms2,data[x:x+3] in terms3,data[x:x+4] in terms4)
            n2+=hits[0]; n3+=hits[1]; n4+=hits[2]; actual+=any(hits)
            bits=255
            for (a,b),row in zip(indices,t):
                bits&=row[(chars[x+a]-2*chars[x+b])&63]
                if not bits: break
            assert bits or not any(hits)
            possible+=bool(bits)
            if bits and not resumed:
                if count>6+x//12:
                    left+=len(data)-x
                    resumed=True
                count+=1
    return n2,n3,n4,actual,possible,length,round(100*possible/length,2),round(100*left/total,2)
def print_census():
    print('panel lang size tag nrules nkeys remap nonascii_start width1 width2 width3 width4plus docs retries_old retries_now upper_t0 upper_t1')
    for name,lang,band,tag,rules,keys,source,unstable,docs in plan():
        n1,n2,n3,n4=([len(w.encode()) for w in keys].count(q) for q in (1,2,3,4))
        alphabet=set(''.join(keys))
        old_alphabet=set(normal(''.join(ch for rule in rules[1::2] for ch in rule if ch.isalnum())))
        def attempt(ch,alphabet,new):
            v=normal(ch)
            if ord(ch)>65535:
                if new:return ch in mapping
                return False
            return v!=ch and (not v or (any(c in alphabet for c in v) and (len(ch.encode())!=len(v.encode()) or len(v)!=1)))
        old=sum(any(attempt(ch,old_alphabet,False) for ch in set(t)) for t in docs)
        new=sum(any(attempt(ch,alphabet,True) for ch in set(t)) for t in docs)
        print(name,lang,band,tag,len(rules),len(keys),int(unstable),int(not keys[0][0].isascii()),n1,n2,n3,len(keys)-n1-n2-n3,len(docs),old,new,
              sum(len(t.encode())<384 for t in docs),sum(len(t.encode())<4096 for t in docs))
def print_probes():
    print('panel lang size tag nkeys remap minlen n2words n3words n2hits n3hits n4prefixes exact any starts candidate_pct fallback_byte_pct')
    for name,lang,band,tag,rules,keys,source,unstable,docs in plan():
        words=[w.encode() for w in keys]
        if name not in ('novel','ordinary','fresh','confirm','hold','alternate','veto') or band=='long' or not words[0].isascii(): continue
        lengths=list(map(len,words))
        if min(lengths)<2 or len(words)>512: continue
        print(name,lang,band,tag,len(words),int(unstable),min(lengths),lengths.count(2),lengths.count(3),*probe_docs(words,docs))
if __name__=='__main__':
    (print_probes if 'probes' in sys.argv else print_census)()
