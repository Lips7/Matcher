"""Offline full-walk envelope for saved controls. Prefix filters and early exits excluded."""
from pathlib import Path
from collections import Counter,deque
import re
here=Path(__file__).resolve().parent
root=here.parents[2]
fold=str.maketrans(dict(row.split('\t') for row in (here/'trial/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()))
roots={'natural-other':'rethink/mine/compounds','unseen':'continuum/main/unseen/data'}
with (here.parents[1]/'tenth/control-work/cases.tsv').open() as f:
    fixtures={(panel,case.split('/')[1]) for panel,case in (row.strip().split('\t') for row in f)}
fixtures|={('natural-other',case) for case in ['hi-long-tail512','hi-short-head128','he-short-head128','ar-long-head512']}
def machine(words):
    edges=[{}];end=[False]
    for w in words:
        at=0
        for symbol in w:
            if symbol not in edges[at]:
                edges[at][symbol]=len(edges)
                edges.append({});end.append(False)
            at=edges[at][symbol]
        end[at]=True
    fail=[0]*len(edges)
    pending=deque(edges[0].values())
    while pending:
        i=pending.popleft()
        end[i]|=end[fail[i]]
        for ch,j in edges[i].items():
            f=fail[i]
            while f and ch not in edges[f]:f=fail[f]
            fail[j]=edges[f].get(ch,0)
            pending.append(j)
    def count(text):
        at=hits=0
        for c in text:
            while at and c not in edges[at]:at=fail[at]
            at=edges[at].get(c,0)
            hits+=end[at]
        return hits
    return count
print('case docs bytes scalars sameWidthKnown sameWidthMiss otherWidth acceptingEnds reportPct')
for panel,name in sorted(fixtures):
    folder=root/roots[panel]/'external'
    data=(folder/(name+'.docs')).read_text().splitlines()
    words=(folder/(name+'.rules')).read_text().splitlines()
    if panel=='natural-other':
        words={w.removesuffix('{2,}').replace(r'\b','').translate(fold) for line in words for w in re.split('[&~|]',line)}
        data=[s.translate(fold) for s in data]
    letters=set(''.join(words))
    widths={len(ch.encode()) for ch in letters}
    assert len(widths)==1
    w=widths.pop()
    detect=machine(words)
    chars=Counter(''.join(data))
    known=sum(v for k,v in chars.items() if k in letters)
    same=sum(v for k,v in chars.items() if len(k.encode())==w)
    ends=sum(detect(s) for s in data)
    print(name,len(data),sum(len(s.encode()) for s in data),chars.total(),known,same-known,chars.total()-same,ends,f'{ends/chars.total():.3%}')

# Check all legal BMP scalars, every supplementary lead and both endpoints.
cases=[*range(0xd800),*range(0xe000,0x10000),0x10000,0x3ffff,0x40000,0x7ffff,0x80000,0xbffff,0xc0000,0xfffff,0x100000,0x10ffff]
for i in cases:
    token=chr(i).encode()
    lead=token[0]
    for w in (2,3):
        same=lead&0xe0==0xc0 if w==2 else lead&0xf0==0xe0
        assert same==(len(token)==w)
        if same:
            k=((lead&31)<<6)|(token[1]&63)
            if w==3:k=(k<<6)|(token[2]&63)
            assert k==i
        else:
            assert max(1,8-(lead^255).bit_length())==len(token)
print('checked',len(cases),'scalar cases at both active widths')
