from pathlib import Path
from collections import defaultdict,Counter
from functools import cache
import runpy,re
s=runpy.run_path('prefix-fold.py')
normal=s['normal'];gate=s['gate'];normalized=s['normalized']
@cache
def counts(doc,letters):
    keys={k.encode() for k,v in normal.items() if not v.isascii() and set(v)&letters}
    old=s['classes']['FOLD'][0]
    possible={(x[0],x[1]&56) for x in keys}
    exact={(x[0],x[1]) for x in keys}
    active={x[0] for x in keys}
    out=Counter(sets=1,letters=len(letters),needed=len(keys),total=len(s['FOLD']),skippable=not bool(keys))
    for line in doc.splitlines():
        buf=line.encode()
        out['row']+=1
        out['bytes']+=len(buf)
        for label,allow in [('old',lambda a,b:(a,b&63) in old),('lead',lambda a,b:a in active),('relevant',lambda a,b:(a,b&56) in possible),('exact',lambda a,b:(a,b) in exact),('noop',lambda a,b:False)]:
            base=0; pending=0
            if len(buf)>=128:
                while base+65<=len(buf):
                    n=sum(allow(buf[j],buf[j+1]) for j in range(base,base+64) if buf[j]>=192)
                    if n>8:break
                    pending+=n;base+=64
            n=sum(v<128 or v>=192 for v in buf[base:])
            out[label+'-loads']+=pending+n
            out[label+'-tail']+=n
    return out
sums=defaultdict(Counter)
for panel,root in s['PANELS']:
    folder=s['SCR']/root/'external'
    for l in (folder/'index.tsv').read_text().splitlines():
        case,scope,nd,nw=l.split('\t')
        rules=(folder/(case+'.rules')).read_text().splitlines()
        if gate(scope,rules)!='barrier':continue
        letters=frozenset(ch for i,r in enumerate(rules) for ch in (normalized(r) if i%2 else r) if not ch.isascii())
        doc=(folder/(case+'.docs')).read_text()
        metric=counts(doc,letters)
        for what in [panel,case.split('-')[0], 'all']:
            sums[what]+=metric
if sums:print('panel',*sums['all'])
for key in sums:print(key,*sums[key].values())
