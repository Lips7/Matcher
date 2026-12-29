"""Projection-free raw certificates on the 42 longer folded ordinary sets, lexical upper bound."""
from exposure import *
paths={'rules':'horizon/scope-log/ordinary','west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data'}
def census(path,name,groups,width,docs):
    keys=[k.encode() for k in groups]
    assert min(map(len,keys))>=4 and max(map(len,keys))<=64
    assert all(k==w for k,rs in groups.items() for w in rs)
    assert all(n==1 for rs in groups.values() for entries in rs.values() for f,r,n,g in entries)
    tags={'all'}
    if len(keys)<=128:tags.add('sparse')
    out=Counter(sets=1,keys=len(keys))
    for doc in docs:
        if len(doc.encode())>=4096 and len(keys)>128:
            out['long_bypass']+=1
            continue
        out['docs']+=1
        normal=doc.translate(fold)
        out['lexical']+=sum(1 for key in groups for p in positions(normal,key))
        if any(ch in norm and not ch.isascii() for ch in doc):continue
        assert normal.encode()==doc.encode().lower()
        out['borrowed']+=1
        out['bytes']+=len(doc.encode())
        nohit=True
        for key,rs in groups.items():
            b=key.encode()
            assert len(rs)==1
            terms=rs[key]
            raw=any(r for f,r,n,g in terms)
            only=all(r for f,r,n,g in terms)
            for p in positions(normal,key):
                nohit=False
                span=doc[p:p+len(key)].encode()
                assert span.lower()==b
                changed=span!=b
                out['borrowed_hits']+=1
                out['raw']+=raw
                out['rawonly']+=only
                if not raw:continue
                out['short_raw']+=len(b)<=8
                out['changed']+=changed
                out['edgechanged']+=span[:4]!=b[:4] or span[-4:]!=b[-4:]
                out['callback_omit']+=changed and only and len(b)<=8
                out['capital_checks']+=next((i+1 for i,(x,y) in enumerate(zip(span,b)) if x!=y),len(span))
                out['bytes_short']+=len(b)<=8 and next((i+1 for i,(x,y) in enumerate(zip(span,b)) if x!=y),len(span))
                out['long']+=len(b)>8
                out['guards']+=any(g for f,r,n,g in terms)
                out['span']+=len(b)
        out['nohit']+=nohit
    return out
allrows=[]
for family,rel in paths.items():
    root=S/rel/'external'
    for row in (root/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=row.split('\t')
        if kind!='mixed': continue
        lang,width,band=name.split('-',2)
        docs=(root/(name+'.docs')).read_text().splitlines()
        lines=(root/(name+'.rules')).read_text().splitlines()
        assert len(docs)==int(nd)
        groups,facts,rules=parse(lines)
        assert classify(groups,True)=='long_keys'
        allrows.append((family,name,width,band,census(root,name,groups,width,docs)))
fields=sorted({k for *_,c in allrows for k in c})
with (here/'packed.tsv').open('w') as fp:
    print('family','name','width','band',*fields,sep='\t',file=fp)
    for *key,c in allrows: print(*key,*(c[k] for k in fields),sep='\t',file=fp)
totals=defaultdict(Counter)
for family,name,width,band,c in allrows:
    for tag in ('all','rules' if family=='rules' else 'west',band):
        if tag=='rules' and band=='rules':continue
        totals[tag,width]+=c
print('family width',*fields)
for key,c in sorted(totals.items()):
    print(*key,*(c[k] for k in fields))
