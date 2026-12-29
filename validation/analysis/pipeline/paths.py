"""Exact candidate census by ISA on longer ordinary folded keys for complete APIs.
Rebuild the 12-pair tables as in tenth/general-count.py. No engine invocation."""
from census import *
paths={'rules':'horizon/scope-log/ordinary','west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data'}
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

def model(groups,docs,rows,mul,lanes,partial):
    bykey={w.encode():rs[w] for w,rs in groups.items()}
    words=sorted(bykey)
    filters,chains=build(words,rows,mul)
    C=Counter(sets=1)
    for source in docs:
        owned=any(x in norm and not x.isascii() for x in source)
        raw=source.encode()
        view=source.translate(fold).encode() if owned else raw
        lowered=view.lower()
        if len(view)>=4096 and len(words)>rows*2:
            C['bypass']+=1
            continue
        retire=len(raw)>=4096
        seen=set()
        C['admitted']+=1
        C['owned']+=owned
        scalar=not partial and len(view)<lanes+3
        work=0
        clean=view.translate(clear)
        for p in range(len(view)-3):
            if not scalar:
                a,b,c,d=clean[p:p+4]
                flags=filters[0][(a+mul*b)&(rows-1)] & filters[1][(b+mul*c)&(rows-1)]
                if not flags:continue
                for t,i in zip(filters,pairs(a,b,c,d,mul,rows-1)):
                    flags &= t[i]
                    if not flags:break
                if not flags:continue
                if work>6+p//12:
                    C['handoff']+=1
                    C['left']+=len(view)-p
                    break
                work+=1
            head=hash_slot(view[p:p+4])
            for word in chains.get(head,()):
                C['checks']+=1
                n=len(word)
                if lowered[p:p+n]!=word:continue
                C['hits']+=1
                if n<=8:
                    C['certified']+=1
                    C['parts']+=1+int(n>4)
                if owned:
                    C['owned_cert']+=n<=8
                    continue
                if retire and word in seen:
                    C['retired_cert']+=n<=8
                    continue
                span=raw[p:p+n]
                changed=span!=word
                row=bykey[word]
                anyraw=any(r for f,r,k,g in row)
                if anyraw and n<=8:
                    C['usable']+=1
                    C['changed']+=changed
                    C['saved']+=next((i+1 for i,(x,y) in enumerate(zip(span,word)) if x!=y),n)
                    C['omit']+=changed and all(r for f,r,k,g in row)
                elif anyraw:
                    C['unknown_raw']+=1
                else:
                    C['mapped_cert']+=n<=8
                if retire:
                    i=len(raw[:p].decode())
                    j=i+len(word.decode())
                    if all((not r or not changed) and approve(source,i,j,g) for f,r,k,g in row):
                        seen.add(word)
    assert C['certified']==C['usable']+C['owned_cert']+C['mapped_cert']+C['retired_cert']
    return C

totals=defaultdict(Counter);details=[]
for family,rel in paths.items():
    root=S/rel/'external'
    for row in (root/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=row.split('\t')
        if kind!='mixed': continue
        lang,width,band=name.split('-',2)
        docs=(root/(name+'.docs')).read_text().splitlines()
        lines=(root/(name+'.rules')).read_text().splitlines()
        groups,facts,rules=parse(lines)
        assert all(n==1 for _,n,_ in facts) and all(len(rs)==1 and k in rs for k,rs in groups.items())
        for backend,rows,mul,lanes,partial in [('VBMI',64,-2,64,True),('NEON',64,13,16,False),('AVX2',32,1,32,False),('SSSE3_Wasm',16,-3,16,False)]:
            if len(groups)>rows*(8 if rows==64 else 3):continue
            c=model(groups,docs,rows,mul,lanes,partial)
            details.append((backend,name,c))
            totals[backend,width]+=c
fields=sorted({k for *_,c in details for k in c})
with (here/'paths.tsv').open('w') as fp:
    print('backend','name',*fields,sep='\t',file=fp)
    for backend,name,c in details:print(backend,name,*(c[k] for k in fields),sep='\t',file=fp)
print('backend width',*fields)
for key,c in sorted(totals.items()):print(*key,*(c[k] for k in fields))
